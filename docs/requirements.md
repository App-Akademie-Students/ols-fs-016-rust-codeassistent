# Anforderungen

## Ziel

Ein Codeassistent beantwortet Fragen zu Rust anhand von Markdown-Kursnotizen.

## Funktionale Anforderungen

- Nutzer stellen im Frontend eine Frage und können Rückfragen stellen.
- Das Backend wählt per Schlagwortsuche passende Notizen aus `backend/context/notes/`.
- Das Backend baut aus Antwortregeln, Notizen, Gesprächsverlauf und Frage die Anfrage an Ollama.
- Bei Rückfragen wird der zum Verständnis benötigte Gesprächsverlauf mitgesendet.
- Die Antwort nennt die verwendeten Quellen und weist auf fehlende Informationen in den Notizen hin.
- Das Frontend zeigt Antwort und Quellen an.

## Notizen

Jede Notiz enthält Schlagwörter, Quellenangabe und Aktualisierungsstand.

## Nicht-Ziele (erste Version)

- Keine semantische Suche oder Vektordatenbank.
- Keine Benutzerverwaltung und keine dauerhafte Speicherung von Gesprächen.

## Abnahme

- Eine Frage mit passenden Notizen liefert eine Antwort mit Quellen.
- Eine Frage ohne passende Notiz liefert den Hinweis auf fehlende Informationen.
- Der gesendete Prompt wird für die Auswertung in `eval/` festgehalten.
