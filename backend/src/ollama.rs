//! Client für die Ollama-Schnittstelle `/api/chat` (ohne Streaming).

use serde::{Deserialize, Serialize};
use std::fmt;

/// Eine Nachricht im Chat, z. B. mit der Rolle `system` oder `user`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: &str) -> Self {
        Self { role: "system".into(), content: content.into() }
    }
    pub fn user(content: &str) -> Self {
        Self { role: "user".into(), content: content.into() }
    }
}

/// Fehler beim Aufruf von Ollama.
#[derive(Debug)]
pub enum OllamaError {
    /// Ollama hat mit einem HTTP-Fehlerstatus geantwortet.
    Http { status: u16, body: String },
    /// Server nicht erreichbar oder Verbindung gestört.
    Connection(String),
    /// Antwort war kein gültiges JSON im erwarteten Format.
    InvalidResponse(String),
}

impl fmt::Display for OllamaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http { status, body } => write!(f, "Ollama-Fehler HTTP {status}: {body}"),
            Self::Connection(e) => write!(f, "Ollama nicht erreichbar: {e}"),
            Self::InvalidResponse(e) => write!(f, "Ungültige Ollama-Antwort: {e}"),
        }
    }
}

impl std::error::Error for OllamaError {}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    stream: bool,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: ChatMessage,
}

/// Einfacher Client für `POST {base_url}/api/chat`.
pub struct OllamaClient {
    base_url: String,
    model: String,
}

impl OllamaClient {
    /// `base_url` z. B. `http://localhost:11434`.
    pub fn new(base_url: &str, model: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            model: model.to_string(),
        }
    }

    /// Sendet System- und Nutzernachricht mit `stream: false` und liefert den Antworttext.
    pub fn chat(&self, system: &str, user: &str) -> Result<String, OllamaError> {
        let messages = [ChatMessage::system(system), ChatMessage::user(user)];
        let request = ChatRequest { model: &self.model, messages: &messages, stream: false };
        let url = format!("{}/api/chat", self.base_url);

        match ureq::post(&url).send_json(&request) {
            Ok(response) => {
                let parsed: ChatResponse = response
                    .into_json()
                    .map_err(|e| OllamaError::InvalidResponse(e.to_string()))?;
                Ok(parsed.message.content)
            }
            Err(ureq::Error::Status(status, response)) => Err(OllamaError::Http {
                status,
                body: response.into_string().unwrap_or_default(),
            }),
            Err(e) => Err(OllamaError::Connection(e.to_string())),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    /// Simulierter Server: beantwortet genau eine Anfrage und liefert die Anfrage zurück.
    pub(crate) fn mock_server(status_line: &'static str, body: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut data = Vec::new();
            let mut buf = [0u8; 4096];
            // Header und Body (laut Content-Length) vollständig lesen.
            loop {
                let n = stream.read(&mut buf).unwrap();
                data.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&data).to_string();
                if let Some(pos) = text.find("\r\n\r\n") {
                    let len = text[..pos]
                        .lines()
                        .find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap()))
                        .unwrap_or(0);
                    if data.len() >= pos + 4 + len || n == 0 {
                        break;
                    }
                } else if n == 0 {
                    break;
                }
            }
            let response = format!(
                "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8_lossy(&data).to_string()
        });
        (url, handle)
    }

    #[test]
    fn liefert_antworttext_und_sendet_system_und_nutzernachricht_ohne_streaming() {
        let (url, server) = mock_server(
            "200 OK",
            r#"{"model":"m","message":{"role":"assistant","content":"Hallo aus Ollama"},"done":true}"#,
        );
        let client = OllamaClient::new(&url, "testmodell");
        let answer = client.chat("Regeln", "Frage?").unwrap();
        assert_eq!(answer, "Hallo aus Ollama");

        let request = server.join().unwrap();
        assert!(request.starts_with("POST /api/chat"));
        let json: serde_json::Value =
            serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(json["model"], "testmodell");
        assert_eq!(json["stream"], false);
        assert_eq!(json["messages"][0]["role"], "system");
        assert_eq!(json["messages"][0]["content"], "Regeln");
        assert_eq!(json["messages"][1]["role"], "user");
        assert_eq!(json["messages"][1]["content"], "Frage?");
    }

    #[test]
    fn meldet_http_fehler_mit_status_und_text() {
        let (url, server) = mock_server("404 Not Found", r#"{"error":"model 'x' not found"}"#);
        let client = OllamaClient::new(&url, "x");
        let err = client.chat("s", "u").unwrap_err();
        server.join().unwrap();
        match err {
            OllamaError::Http { status, body } => {
                assert_eq!(status, 404);
                assert!(body.contains("not found"));
            }
            other => panic!("unerwarteter Fehler: {other}"),
        }
    }

    #[test]
    fn meldet_ungueltige_antwort() {
        let (url, server) = mock_server("200 OK", "kein json");
        let err = OllamaClient::new(&url, "m").chat("s", "u").unwrap_err();
        server.join().unwrap();
        assert!(matches!(err, OllamaError::InvalidResponse(_)));
    }
}
