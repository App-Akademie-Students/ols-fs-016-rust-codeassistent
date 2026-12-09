# Rust-Codeassistent

Ein Codeassistent, der Fragen zu Rust anhand von Markdown-Kursnotizen beantwortet. Das Projekt entsteht im Rahmen eines Kurses zu **Context Engineering**: Das Modell erhält nicht sein gesamtes Wissen, sondern nur gezielt ausgewählten Kontext.

## Thematik

Das Rust-Backend wählt per Schlagwortsuche passende Notizen aus `backend/context/notes/`, baut daraus zusammen mit den Antwortregeln, dem nötigen Gesprächsverlauf und der Frage den Prompt und sendet ihn an Ollama. Die Antwort nennt die verwendeten Quellen und weist auf fehlende Informationen in den Notizen hin. Das TypeScript-Frontend erfasst Fragen und Rückfragen und zeigt Antwort und Quellen an.

```
Frontend (TypeScript, Vite) --HTTP/JSON--> Backend (Rust) --> Ollama
                                              |
                                  backend/context/ (Regeln, Notizen)
```

Die erste Version nutzt bewusst eine einfache Schlagwortsuche, keine semantische Suche und keine Vektordatenbank. Gespräche werden nicht dauerhaft gespeichert.

## Projektstruktur

| Pfad | Inhalt |
|------|--------|
| `backend/` | Rust-Anwendung: HTTP-Schnittstelle, Schlagwortsuche, Prompt-Aufbau, Ollama-Aufruf |
| `backend/context/answer-instructions.md` | Antwortregeln für das Modell |
| `backend/context/notes/` | Kursnotizen (Schlagwörter, Quelle, Aktualisierungsstand) |
| `frontend/` | TypeScript-Oberfläche mit Vite |
| `docs/` | `requirements.md` (Anforderungen), `architecture.md` (Aufbau) |
| `eval/` | Testfragen, gesendete Prompts, Messdaten, Auswertung (`dev-evaluation.md`) |
| `CLAUDE.md` | Arbeitsanweisungen für Claude Code |

## Abhängigkeiten

**Werkzeuge**

- Rust-Toolchain mit Cargo (Edition 2024, also aktuelle stabile Version)
- Node.js und npm
- [Ollama](https://ollama.com) mit einem lokal geladenen Modell (für den Modellaufruf, sobald implementiert)

**Bibliotheken** (Stand: Gerüst)

- Backend: `ureq` 2 (blockierender HTTP-Client, Feature `json`) für den Ollama-Aufruf, `serde` und `serde_json` für JSON
- Frontend (Dev): `typescript` ^7.0.2, `vite` ^8.4.2

## Wichtige Kommandos

Backend (im Ordner `backend/`):

```bash
cargo run      # Anwendung starten
cargo build    # kompilieren
cargo test     # Tests ausführen (der Ollama-Client wird mit einem simulierten Server getestet, Ollama muss dafür nicht laufen)
cargo check    # schnelle Prüfung ohne Build
```

Frontend (im Ordner `frontend/`):

```bash
npm install        # Abhängigkeiten installieren
npm run dev        # Entwicklungsserver starten
npm run build      # Typprüfung (tsc) und Produktionsbuild
npm run preview    # Build lokal ansehen
```

Ollama:

```bash
ollama pull <modell>   # Modell laden
ollama serve           # Server starten (Standard: http://localhost:11434)
```

## Stand

Vorhanden: Verzeichnisgerüst, Projektinitialisierung, Dokumentation, Kursnotizen, Schlagwortsuche (`retrieval.rs`), Prompt-Aufbau (`context.rs`) und Ollama-Client für `/api/chat` ohne Streaming (`ollama.rs`, bisher nur gegen einen simulierten Server getestet). Die Module sind noch nicht verbunden: `main.rs` gibt nur eine Zeile aus. Noch umzusetzen: Ablaufsteuerung (`assistant.rs`), HTTP-Server (`api.rs`) und Frontend-Oberfläche.
