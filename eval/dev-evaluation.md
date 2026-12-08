# Entwicklungsevaluation

| Lauf | Prompt | Prüfergebnis | Modell | Input | Output | Cache geschrieben | Cache gelesen | Gesamttokens | Dauer |
|------|--------|--------------|--------|------:|-------:|------------------:|--------------:|-------------:|-------|
| D00 | [prompts/d00.md](prompts/d00.md) | Bestanden: alle 27 vorgesehenen Dateien und 8 Verzeichnisse vorhanden (26 Dateien neu leer angelegt, `CLAUDE.md` bereits vorhanden), `CLAUDE.md` unverändert. | claude-sonnet-5-5 | 8 | 1.405 | 37.938 | 199.011 | 238.362 | offen (nicht gemessen) |
| D01 | [prompts/d01.md](prompts/d01.md) | Bestanden: Git-Repository (Branch `main`) im Projektstamm angelegt, `.gitignore` ergänzt (`backend/target/` wird ignoriert), `backend/` per `cargo init --bin` als Binärprojekt `rust-codeassistent` initialisiert; `cargo run` gibt „Rust-Codeassistent“ aus; `git status` zeigt alle Projektdateien als untracked, kein Commit (übernimmt der Nutzer). Die leeren D00-Platzhalter `Cargo.toml`, `Cargo.lock`, `main.rs` wurden dafür ersetzt. | claude-sonnet-5-5 | 16 | 2.358 | 38.066 | 448.101 | 488.541 | offen (nicht gemessen) |
| D02 | [prompts/d02.md](prompts/d02.md) | Bestanden: Vite (v8.4.2) mit TypeScript in `frontend/` eingerichtet (`package.json`, `index.html`, `tsconfig.json`, `vite.config.ts`, `src/main.ts`); Startseite enthält nur die Überschrift „Rust-Codeassistent“; `npm run build` (tsc + vite build) erfolgreich, `dist/index.html` enthält die Überschrift. `dist/` und `node_modules/` sind per `.gitignore` ausgeschlossen. | claude-sonnet-5-5 | 12 | 1.929 | 37.384 | 322.635 | 361.960 | offen (nicht gemessen) |
| D03 | [prompts/d03.md](prompts/d03.md) | Bestanden: `docs/requirements.md` (Ziel, funktionale Anforderungen, Notizen, Nicht-Ziele, Abnahme) und `docs/architecture.md` (Überblick, Modulaufteilung `models.rs`/`api.rs`/`assistant.rs`, Anfrageablauf, Abhängigkeiten) kurz beschrieben; nur Dokumentation, kein Code geändert, daher kein Build-Lauf. | claude-sonnet-5-5 | 8 | 2.295 | 36.372 | 202.937 | 241.612 | offen (nicht gemessen) |
| D04 | [prompts/d04.md](prompts/d04.md) | Bestanden: `ownership.md`, `references.md`, `copy.md`, `option-result.md` enthalten je Schlagwörter, Quelle, Aktualisierungsstand, Erklärung und Rust-Beispiel; `answer-instructions.md` mit 8 Antwortregeln (nur Notizen, Quellen nennen, Lücken ausweisen, Gesprächsverlauf, Prompt-Injection). Nur Inhalte, kein Code, daher kein Build; Beispiele nicht kompiliert. | claude-sonnet-5-5 | 10 | 4.138 | 39.483 | 269.480 | 313.111 | offen (nicht gemessen) |

Messwerte: `ccusage claude session --id 18ef8d56-a47f-40ab-93ab-99bd6ea8ba5b`, abgefragt vor Abschluss von D00 (Stand ohne die letzten Schritte).
Messwerte D01: ccusage-Sitzung 875aaf65-7803-49fc-b8b5-eecf30c4edb3 (Zuordnung per Prompt-Text geprüft), abgefragt vor Abschluss von D01 (Stand ohne die letzten Schritte).

Messwerte D02: ccusage-Sitzung a15796cb-dd31-41b9-b005-66d49535dc28 (Zuordnung per Prompt-Text geprüft), abgefragt vor Abschluss von D02 (Stand ohne die letzten Schritte).

Messwerte D03: ccusage-Sitzung 4cde9d4a-f9e5-4f01-a7f5-bd1d06a73158 (Zuordnung per Prompt-Text geprüft), abgefragt vor Abschluss von D03 (Stand ohne die letzten Schritte).

Messwerte D04: ccusage-Sitzung 7bcbed97-356d-4599-9219-e845953233b4 (Zuordnung per Prompt-Text geprüft), abgefragt vor Abschluss von D04 (Stand ohne die letzten Schritte).
