//! Anfrageablauf: Notizen auswählen, Nachricht aufbauen, Ollama aufrufen,
//! Antwort mit Quellen zurückgeben. Kennt weder HTTP noch JSON.

use crate::context::build_user_message;
use crate::models::{Answer, CourseNote, Source};
use crate::ollama::{OllamaClient, OllamaError};
use crate::retrieval::search;

/// Hält Notizen, Antwortregeln und Ollama-Client für alle Anfragen.
pub struct Assistant {
    notes: Vec<CourseNote>,
    system: String,
    client: OllamaClient,
}

impl Assistant {
    pub fn new(notes: Vec<CourseNote>, system: String, client: OllamaClient) -> Self {
        Self { notes, system, client }
    }

    pub fn ask(&self, question: &str) -> Result<Answer, OllamaError> {
        answer(question, &self.notes, &self.system, &self.client)
    }
}

/// Beantwortet eine Frage. `system` sind die Antwortregeln.
/// Ohne passende Notiz wird Ollama mit einem Hinweis darauf gefragt, die Quellenliste ist leer.
pub fn answer(
    question: &str,
    notes: &[CourseNote],
    system: &str,
    client: &OllamaClient,
) -> Result<Answer, OllamaError> {
    let hits = search(notes, question);
    let user = build_user_message(question, &hits);
    let text = client.chat(system, &user)?;
    let sources = hits
        .iter()
        .map(|n| Source {
            file: n.file.clone(),
            title: n.title.clone(),
            source: n.source.clone(),
            updated: n.updated.clone(),
        })
        .collect();
    Ok(Answer { text, sources })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ollama::tests::mock_server;
    use crate::retrieval::load_notes;
    use std::path::Path;

    const REPLY: &str = r#"{"message":{"role":"assistant","content":"Simulierte Antwort"}}"#;

    fn notes() -> Vec<CourseNote> {
        load_notes(&Path::new(env!("CARGO_MANIFEST_DIR")).join("context/notes")).unwrap()
    }

    /// Nachrichten aus der Anfrage, die beim simulierten Server angekommen ist.
    fn sent_messages(request: &str) -> serde_json::Value {
        let body = request.split_once("\r\n\r\n").unwrap().1;
        serde_json::from_str::<serde_json::Value>(body).unwrap()["messages"].clone()
    }

    #[test]
    fn liefert_antwort_mit_quellen_der_ausgewaehlten_notiz() {
        let (url, server) = mock_server("200 OK", REPLY);
        let notes = notes();
        let client = OllamaClient::new(&url, "testmodell");
        let result = answer("Was passiert bei String?", &notes, "Regeln", &client).unwrap();

        assert_eq!(result.text, "Simulierte Antwort");
        let note = notes.iter().find(|n| n.file == "ownership.md").unwrap();
        assert_eq!(
            result.sources,
            vec![Source {
                file: note.file.clone(),
                title: note.title.clone(),
                source: note.source.clone(),
                updated: note.updated.clone(),
            }]
        );

        let messages = sent_messages(&server.join().unwrap());
        assert_eq!(messages[0]["content"], "Regeln");
        let user = messages[1]["content"].as_str().unwrap();
        assert!(user.contains(note.content.trim()));
        assert!(user.contains("Was passiert bei String?"));
    }

    #[test]
    fn ohne_treffer_bleiben_quellen_leer_und_ollama_erhaelt_den_hinweis() {
        let (url, server) = mock_server("200 OK", REPLY);
        let client = OllamaClient::new(&url, "testmodell");
        let result =
            answer("Wie funktionieren asynchrone Streams?", &notes(), "Regeln", &client).unwrap();

        assert_eq!(result.text, "Simulierte Antwort");
        assert!(result.sources.is_empty());
        let messages = sent_messages(&server.join().unwrap());
        let user = messages[1]["content"].as_str().unwrap();
        assert!(user.contains("Keine passenden Kursnotizen gefunden."));
    }

    #[test]
    fn reicht_ollama_fehler_weiter() {
        let (url, server) = mock_server("500 Internal Server Error", r#"{"error":"kaputt"}"#);
        let client = OllamaClient::new(&url, "testmodell");
        let err = answer("String", &notes(), "Regeln", &client).unwrap_err();
        server.join().unwrap();
        assert!(matches!(err, OllamaError::Http { status: 500, .. }));
    }
}
