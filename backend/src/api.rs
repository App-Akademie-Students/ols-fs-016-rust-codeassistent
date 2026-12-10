//! HTTP-Schnittstelle: `POST /api/ask`. Wandelt JSON in Aufrufe von `assistant.rs` und zurück.

use serde::Deserialize;
use serde_json::json;
use tiny_http::{Header, Method, Request, Response, Server};

use crate::assistant::Assistant;

#[derive(Deserialize)]
struct AskRequest {
    question: String,
}

/// Bearbeitet Anfragen nacheinander, solange der Server läuft.
pub fn serve(server: &Server, assistant: &Assistant) {
    for mut request in server.incoming_requests() {
        let (status, body) = handle(&mut request, assistant);
        let header = Header::from_bytes("Content-Type", "application/json; charset=utf-8")
            .expect("gültiger Header");
        let response = Response::from_string(body)
            .with_status_code(status)
            .with_header(header);
        if let Err(e) = request.respond(response) {
            eprintln!("Antwort konnte nicht gesendet werden: {e}");
        }
    }
}

/// Liefert HTTP-Status und JSON-Text zu einer Anfrage.
fn handle(request: &mut Request, assistant: &Assistant) -> (u16, String) {
    if request.url() != "/api/ask" {
        return error(404, "Unbekannter Pfad");
    }
    if *request.method() != Method::Post {
        return error(405, "Nur POST ist erlaubt");
    }
    let Ok(ask) = serde_json::from_reader::<_, AskRequest>(request.as_reader()) else {
        return error(400, "Erwartet wird JSON mit dem Feld \"question\"");
    };
    if ask.question.trim().is_empty() {
        return error(400, "Die Frage ist leer");
    }
    match assistant.ask(&ask.question) {
        Ok(answer) => (200, json!(answer).to_string()),
        Err(e) => {
            // Details nur ins Log, nicht an den Aufrufer.
            eprintln!("{e}");
            error(502, "Ollama ist nicht erreichbar oder hat fehlerhaft geantwortet")
        }
    }
}

fn error(status: u16, message: &str) -> (u16, String) {
    (status, json!({ "error": message }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ollama::OllamaClient;
    use crate::ollama::tests::mock_server;
    use crate::retrieval::load_notes;
    use std::net::TcpListener;
    use std::path::Path;
    use std::thread;

    /// Startet die Schnittstelle auf einem freien Port und liefert die URL von `/api/ask`.
    fn start_api(ollama_url: &str) -> String {
        let notes = load_notes(&Path::new(env!("CARGO_MANIFEST_DIR")).join("context/notes")).unwrap();
        let client = OllamaClient::new(ollama_url, "testmodell");
        let assistant = Assistant::new(notes, "Regeln".into(), client);
        let server = Server::http("127.0.0.1:0").unwrap();
        let url = format!("http://{}/api/ask", server.server_addr().to_ip().unwrap());
        thread::spawn(move || serve(&server, &assistant));
        url
    }

    /// Sendet `body` per POST und liefert Status und JSON, auch bei Fehlerstatus.
    fn post(url: &str, body: &str) -> (u16, serde_json::Value) {
        let response = match ureq::post(url).send_string(body) {
            Ok(r) => r,
            Err(ureq::Error::Status(_, r)) => r,
            Err(e) => panic!("Anfrage fehlgeschlagen: {e}"),
        };
        (response.status(), response.into_json().unwrap())
    }

    #[test]
    fn erfolg_liefert_text_und_quellen() {
        let (ollama, mock) = mock_server(
            "200 OK",
            r#"{"message":{"role":"assistant","content":"Simulierte Antwort"}}"#,
        );
        let (status, json) = post(&start_api(&ollama), r#"{"question":"Was passiert bei String?"}"#);

        assert_eq!(status, 200);
        assert_eq!(json["text"], "Simulierte Antwort");
        assert_eq!(json["sources"].as_array().unwrap().len(), 1);
        let source = &json["sources"][0];
        assert_eq!(source["file"], "ownership.md");
        for field in ["title", "source", "updated"] {
            assert!(!source[field].as_str().unwrap().is_empty(), "{field} fehlt");
        }
        assert!(mock.join().unwrap().contains("Was passiert bei String?"));
    }

    #[test]
    fn leere_frage_liefert_400() {
        // Ollama wird nicht aufgerufen, die Adresse bleibt ungenutzt.
        let url = start_api("http://127.0.0.1:1");
        for body in [r#"{"question":""}"#, r#"{"question":"  \n "}"#] {
            let (status, json) = post(&url, body);
            assert_eq!(status, 400);
            assert_eq!(json["error"], "Die Frage ist leer");
        }
    }

    #[test]
    fn unerreichbares_ollama_liefert_502() {
        // Freien Port belegen und sofort freigeben: dort hört niemand.
        let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let (status, json) = post(&start_api(&format!("http://{addr}")), r#"{"question":"String"}"#);

        assert_eq!(status, 502);
        assert!(json["error"].as_str().unwrap().contains("Ollama"));
    }
}
