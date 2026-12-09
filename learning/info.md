# Info

## Sessiondaten
zeigt dir die zuletzt aktive Claude-Sitzung mit Projektpfad, Modell und Tokenzahlen:

### Tabelle: Token Input/Output
npx ccusage@latest claude session --breakdown


## Lezte Session: Token Input/Output
(npx ccusage@latest claude session --json | ConvertFrom-Json).sessions | Sort-Object lastActivity -Descending | Select-Object -First 1 | Format-List projectPath, lastActivity, sessionId, modelsUsed, inputTokens, outputTokens, cacheCreationTokens, cacheReadTokens

## Ablaufplan (vorerst)

Wir beben der Reihe nach die folgenden Steps als Prompt claude.
Damit Prompts mit protokolliert werden, beginnen diese mit D0... (z.B. D08)
Bei einer ergänzenden Zwischenfrage ist es für die Zurordnung gut, wenn diese mit 
Zu D0... beginnen.
| Schritt | Aufgabe | Ergebnis bzw. Abnahmekriterium | Stand |
|---|---|---|---|
| D00 | Projektgerüst anlegen | Verzeichnisstruktur und leere Dateien für den Rust-Codeassistenten sind angelegt. | Angelegt, Abnahme offen |
| D01 | Git und Cargo einrichten | `cargo run` gibt „Rust-Codeassistent“ aus. Git-Status geprüft. | Geprüft |
| D02 | Frontend mit Vite und TypeScript einrichten | Das Frontend-Gerüst lässt sich mit `npm run build` bauen. | Geprüft |
| D03 | Anforderungen und Architektur dokumentieren | `docs/requirements.md` und `docs/architecture.md` beschreiben Projektziel, Aufbau und Zuständigkeiten. | Geprüft |
| D04 | Fachlichen Kontext erstellen | Vier Rust-Kursnotizen enthalten Erklärung, Beispiel, Schlagwörter und Quelle. `answer-instructions.md` enthält die Antwortregeln. | Umgesetzt |
| D05 | Kursnotizen laden und durchsuchen | `models.rs` definiert `CourseNote`. `retrieval.rs` lädt die Notizen und wählt anhand der Frage passende Treffer aus. |Geplant|
| D06 | Modellnachrichten zusammenstellen | `context.rs` bildet die Systemnachricht aus den Antwortregeln und die Nutzernachricht aus Frage und Treffern. Beide Fälle sind getestet – mit und ohne Treffer. |Geplant|
| D07 | Ollama-Client implementieren | `ollama.rs` sendet beide Nachrichten an `/api/chat` und liest den Antworttext. Ein simulierter Server prüft Anfrage und Fehlerfälle. | Geplant |
| D08 | Anfrageablauf verbinden | `assistant.rs` verbindet Suche, Nachrichtenaufbau und Modellaufruf. Der Test mit simuliertem Ollama liefert Antworttext und verwendete Quellen. | Geplant |
| D09 | HTTP-Endpunkt bereitstellen | `api.rs` nimmt eine Frage entgegen und liefert Antworttext und Quellen als JSON. | Geplant |
| D10 | Frontend anbinden | Im Browser lässt sich eine Frage absenden. Antwort und Quellen werden angezeigt. Ollama wird für die Prüfung noch simuliert. | Geplant |
| D11 | Gesamtablauf mit echtem Ollama prüfen | Eine im Browser gestellte Rust-Frage erhält über das Backend eine Antwort des lokalen Modells. | Geplant |
| D12 | Laufzeitmessung einrichten und durchführen | Für feste Testfragen werden Treffer, Eingabe- und Ausgabetokens, Antwortzeit und fachliches Prüfergebnis erfasst. | Geplant |