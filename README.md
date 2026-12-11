# Rust-Codeassistent

Ein Lernprojekt zu **Context Engineering**. Der Assistent beantwortet Rust-Fragen auf Deutsch anhand von Markdown-Kursnotizen zu Ownership, Copy, Referenzen, Option und Result.

## Lokal starten

Du brauchst Rust mit Cargo (Edition 2024), Node.js (`^20.19.0 || >=22.12.0`) mit npm und [Ollama](https://ollama.com).

1. Starte Ollama mit `ollama serve`, falls es noch nicht läuft. Lade in einem weiteren Terminal das Modell aus der Beispielkonfiguration.

   ```powershell
   ollama pull qwen3-instruct:4b
   ```

2. Starte das Backend. Die Befehle beginnen im Projektstamm. Falls `backend/.env` bereits existiert, verwende die vorhandene Datei und prüfe den eingetragenen Modellnamen.

   ```powershell
   cd backend
   Copy-Item .env.example .env
   cargo run
   ```

3. Starte das Frontend in einem weiteren Terminal vom Projektstamm aus und öffne die von Vite ausgegebene Adresse (üblicherweise `http://localhost:5173`).

   ```powershell
   cd frontend
   npm ci
   npm run dev
   ```

### Konfiguration

Umgebungsvariablen haben Vorrang vor den Werten in `backend/.env`. Der Vite-Entwicklungsserver leitet `/api` anhand von `BIND_ADDR` an das Backend weiter.

| Variable | Wert in der Vorlage | Verhalten ohne Einstellung |
| --- | --- | --- |
| `OLLAMA_URL` | `http://localhost:11434` | `http://localhost:11434` |
| `OLLAMA_MODEL` | `qwen3-instruct:4b` | Pflichtangabe |
| `BIND_ADDR` | `127.0.0.1:8080` | `127.0.0.1:3000` |

## Funktionsweise und aktueller Stand

1. Das TypeScript-Frontend sendet die aktuelle Frage als JSON an `POST /api/ask`.
2. Das Rust-Backend wählt per Schlagwortsuche passende Kursnotizen aus und sendet Frage, Notizen und Antwortregeln an Ollama (`/api/chat`, ohne Streaming).
3. Das Frontend zeigt den Modelltext und die vom Backend ausgewählten Quellen mit Aktualisierungsstand an. Bei einer Frage ohne Treffer bleibt die Quellenliste leer. Die Antwortregeln fordern das Modell dann auf, auf die fehlende Information hinzuweisen.

Jede Anfrage wird einzeln verarbeitet. Rückfragen mit Gesprächsverlauf stehen noch aus. Die dokumentierte Laufzeitevaluation zeigt, dass das Modell trotz passender Quellen fachliche Fehler machen kann, etwa beim Freigabezeitpunkt eines verschobenen `String`.

## Projektstruktur

| Pfad | Inhalt |
| --- | --- |
| [backend/](backend/) | Rust-Server, HTTP-Schnittstelle, Schlagwortsuche, Prompt-Aufbau und Ollama-Client |
| [Antwortregeln](backend/context/answer-instructions.md) und [Kursnotizen](backend/context/notes/) | Kontext für die Modellanfrage |
| [frontend/](frontend/) | TypeScript-Oberfläche mit Vite |
| [Anforderungen](docs/requirements.md) und [Architektur](docs/architecture.md) | Projektziele und technischer Aufbau |
| [eval/](eval/) | Testfragen, gesendete Prompts und Auswertungen |

## Prüfen und auswerten

- Backend im Ordner `backend/` mit `cargo test` testen. Die Tests verwenden für den Modellaufruf einen simulierten Server. `cargo check` prüft das Backend ohne ausführbaren Build.
- Frontend im Ordner `frontend/` mit `npm run build` typprüfen und bauen. `npm run preview` zeigt den Build lokal an.
- Die bisherigen Ergebnisse stehen in der [Entwicklungsevaluation](eval/dev-evaluation.md), der [Browserprüfung](eval/d11-browsertest.md) und der [Laufzeitevaluation](eval/runtime-evaluation.md). Der [HTML-Bericht](eval/report.html) fasst Entwicklungs- und Laufzeitdaten zusammen.
- Für eine neue Laufzeitmessung unter Windows im Ordner `backend/` zuerst `cargo build` ausführen. Anschließend vom Projektstamm aus `node eval/measure.mjs eval/rohdaten.json` starten. Das Skript benötigt das lokale Modell `qwen3-instruct:4b` und freie Ports `8091` und `11500`. Es stellt die [Testfragen](eval/questions.json) je dreimal und speichert Prompts, Antworten, Tokenzahlen und Antwortzeiten in der angegebenen JSON-Datei.

## Beispielfragen

| Thema                   | Frage für den Rust-Codeassistenten                                                                      |
| ----------------------- | ------------------------------------------------------------------------------------------------------- |
| Ownership               | `let b = a;` – wer besitzt danach den `String`, und wann wird er freigegeben?                           |
| Copy                    | `let b = a;` – warum kann ich bei einem `i32` danach beide Variablen ausgeben?                          |
| Referenzen              | Wie kann eine Funktion einen `String` über eine Referenz lesen, während der Aufrufer den Besitz behält? |
| Veränderbare Referenz   | Was erlaubt `&mut`, wenn eine Funktion Text an einen `String` anhängen soll?                            |
| Option                  | Wie drücke ich mit `Option` aus, dass eine Suche keinen Treffer ergeben hat?                            |
| Result                  | Wann ist `Result` sinnvoller als `Option`, wenn das Lesen einer Datei fehlschlägt?                      |
| Ohne passende Kursnotiz | Wie funktionieren asynchrone Streams in Rust?                                                           |
