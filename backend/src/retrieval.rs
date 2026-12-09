//! Laden der Kursnotizen und Schlagwortsuche.

use std::fs;
use std::path::Path;

use crate::models::CourseNote;

/// Lädt alle `.md`-Dateien aus `dir`, sortiert nach Dateiname.
pub fn load_notes(dir: &Path) -> Result<Vec<CourseNote>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut notes = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let content = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            notes.push(parse_note(file, content));
        }
    }
    notes.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(notes)
}

/// Liest Titel und Kopfzeilen (`Schlagwörter:`, `Quelle:`, `Aktualisierungsstand:`) aus dem Markdown.
fn parse_note(file: String, content: String) -> CourseNote {
    let mut title = String::new();
    let mut keywords = Vec::new();
    let mut source = String::new();
    let mut updated = String::new();
    for line in content.lines() {
        if let Some(t) = line.strip_prefix("# ") {
            if title.is_empty() {
                title = t.trim().to_string();
            }
        } else if let Some(k) = line.strip_prefix("Schlagwörter:") {
            keywords = k.split(',').map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect();
        } else if let Some(s) = line.strip_prefix("Quelle:") {
            source = s.trim().to_string();
        } else if let Some(u) = line.strip_prefix("Aktualisierungsstand:") {
            updated = u.trim().to_string();
        }
    }
    CourseNote { file, title, keywords, source, updated, content }
}

/// Zerlegt Text in Kleinbuchstaben-Wörter (Buchstaben, Ziffern, `_`).
fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// Ein Schlagwort trifft, wenn seine Wörter in der Frage direkt hintereinander vorkommen.
fn keyword_matches(keyword: &str, question_words: &[String]) -> bool {
    let kw = tokenize(keyword);
    !kw.is_empty() && question_words.windows(kw.len()).any(|w| w == kw.as_slice())
}

/// Liefert die Notizen mit mindestens einem passenden Schlagwort,
/// die mit den meisten Treffern zuerst. Ohne Treffer ist das Ergebnis leer.
pub fn search<'a>(notes: &'a [CourseNote], question: &str) -> Vec<&'a CourseNote> {
    let words = tokenize(question);
    let mut hits: Vec<(usize, &CourseNote)> = notes
        .iter()
        .map(|n| (n.keywords.iter().filter(|k| keyword_matches(k, &words)).count(), n))
        .filter(|(score, _)| *score > 0)
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0)); // stabil: gleiche Trefferzahl behält Dateireihenfolge
    hits.into_iter().map(|(_, n)| n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files_for(question: &str) -> Vec<String> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/notes");
        let notes = load_notes(&dir).expect("Notizen laden");
        search(&notes, question).iter().map(|n| n.file.clone()).collect()
    }

    #[test]
    fn loads_all_notes_with_metadata() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/notes");
        let notes = load_notes(&dir).unwrap();
        assert_eq!(notes.len(), 4);
        assert!(notes.iter().all(|n| !n.title.is_empty() && !n.keywords.is_empty()
            && !n.source.is_empty() && !n.updated.is_empty()));
    }

    #[test]
    fn string_finds_ownership() {
        assert_eq!(files_for("String"), vec!["ownership.md"]);
    }

    #[test]
    fn i32_finds_copy() {
        assert_eq!(files_for("i32"), vec!["copy.md"]);
    }

    #[test]
    fn unknown_topic_finds_nothing() {
        assert!(files_for("Wie funktionieren asynchrone Streams?").is_empty());
    }
}
