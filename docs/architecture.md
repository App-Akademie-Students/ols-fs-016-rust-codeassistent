# Architektur

## Überblick

```
Frontend (TypeScript, Vite) --HTTP/JSON--> Backend (Rust) --> Ollama
                                              |
                                  backend/context/ (Regeln, Notizen)
```

## Module im Backend (`backend/src/`)

| Modul | Aufgabe |
|-------|---------|
| `models.rs` | Gemeinsame Datentypen, z. B. Anfrage, Nachricht, Notiz, Quelle, Antwort. Enthält keine Logik für HTTP oder Ollama. |
| `api.rs` | HTTP-Schnittstelle: nimmt Anfragen entgegen, wandelt JSON in Typen aus `models.rs` und gibt die Antwort zurück. Ruft `assistant.rs` auf. |
| `assistant.rs` | Anfrageablauf: Notizen auswählen, Prompt aufbauen, Ollama aufrufen, Antwort mit Quellen zurückgeben. |

### Zuständigkeiten

- **`models.rs` (Datentypen):** definiert die gemeinsamen Typen, z. B. `CourseNote` (Dateiname, Titel, Schlagwörter, Quelle, Aktualisierungsstand, Inhalt). Keine Ein-/Ausgabe, kein HTTP, kein Ollama.
- **`api.rs` (HTTP):** nimmt Anfragen entgegen, wandelt JSON in Typen aus `models.rs` und zurück, kennt den Ablauf der Antworterstellung nicht. Ruft nur `assistant.rs` auf.
- **`assistant.rs` (Ablaufsteuerung):** steuert den Ablauf einer Anfrage (Notizen suchen, Prompt aufbauen, Ollama aufrufen, Quellen zusammenstellen). Kennt weder HTTP noch JSON.
- **`retrieval.rs` (Notizen):** lädt die Markdown-Notizen aus `backend/context/notes/` als `CourseNote` und sucht anhand ihrer Schlagwörter passende Notizen (`load_notes`, `search`).

Die Hilfsmodule `retrieval.rs` (Schlagwortsuche), `context.rs` (Laden von Regeln und Notizen) und `ollama.rs` (Modellaufruf) sind bereits angelegt. `assistant.rs` setzt sie ein. `main.rs` startet den Server.

## Anfrageablauf

1. `api.rs` empfängt Frage und Gesprächsverlauf.
2. `assistant.rs` lässt per Schlagwortsuche passende Notizen wählen.
3. `assistant.rs` baut den Prompt aus Antwortregeln, Notizen, Verlauf und Frage.
4. `ollama.rs` sendet den Prompt an Ollama.
5. `api.rs` liefert Antwort und Quellen an das Frontend.

## Abhängigkeiten

`api.rs` → `assistant.rs` → (`retrieval.rs`, `context.rs`, `ollama.rs`). Alle Module nutzen `models.rs`.
