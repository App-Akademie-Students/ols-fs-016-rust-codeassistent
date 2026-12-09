//! Aufbau der Modellnachrichten: Systemnachricht aus den Antwortregeln,
//! Nutzernachricht aus Frage und gefundenen Kursnotizen. Kein Ollama-Aufruf.

use std::fs;
use std::path::Path;

use crate::models::CourseNote;

/// Lädt die Antwortregeln (z. B. `context/answer-instructions.md`) als Systemnachricht.
pub fn load_system_message(path: &Path) -> Result<String, String> {
    fs::read_to_string(path)
        .map(|text| text.trim().to_string())
        .map_err(|e| format!("Antwortregeln {} nicht lesbar: {e}", path.display()))
}

/// Baut die Nutzernachricht aus den Treffern und der Frage.
/// Ohne Treffer steht ein ausdrücklicher Hinweis darauf in der Nachricht.
pub fn build_user_message(question: &str, notes: &[&CourseNote]) -> String {
    let mut msg = String::from("## Kursnotizen\n\n");
    if notes.is_empty() {
        msg.push_str("Keine passenden Kursnotizen gefunden.\n");
    }
    for note in notes {
        msg.push_str(&format!(
            "### Notiz: {}\nQuelle: {}\nAktualisierungsstand: {}\n\n{}\n\n",
            note.title,
            note.source,
            note.updated,
            note.content.trim()
        ));
    }
    msg.push_str(&format!("## Frage\n\n{}\n", question.trim()));
    msg
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retrieval::{load_notes, search};

    fn notes_dir() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("context/notes")
    }

    #[test]
    fn systemnachricht_enthaelt_antwortregeln() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("context/answer-instructions.md");
        let system = load_system_message(&path).unwrap();
        assert!(system.starts_with("# Antwortregeln"));
        assert!(system.contains("Quellen"));
    }

    #[test]
    fn fehlende_datei_liefert_fehler() {
        assert!(load_system_message(Path::new("gibt-es-nicht.md")).is_err());
    }

    #[test]
    fn nutzernachricht_mit_treffer() {
        let notes = load_notes(&notes_dir()).unwrap();
        let hits = search(&notes, "String");
        let msg = build_user_message("Was passiert bei String?", &hits);
        assert!(msg.contains("### Notiz:"));
        assert!(msg.contains(&hits[0].source));
        assert!(msg.contains(&hits[0].updated));
        assert!(msg.contains("## Frage\n\nWas passiert bei String?"));
        assert!(!msg.contains("Keine passenden"));
    }

    #[test]
    fn nutzernachricht_ohne_treffer() {
        let notes = load_notes(&notes_dir()).unwrap();
        let hits = search(&notes, "Wie funktionieren asynchrone Streams?");
        assert!(hits.is_empty());
        let msg = build_user_message("Wie funktionieren asynchrone Streams?", &hits);
        assert!(msg.contains("Keine passenden Kursnotizen gefunden."));
        assert!(!msg.contains("### Notiz:"));
        assert!(msg.contains("asynchrone Streams"));
    }
}
