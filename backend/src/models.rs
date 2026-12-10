//! Gemeinsame Datentypen. Enthält keine Logik für HTTP oder Ollama.

use serde::Serialize;

/// Eine Kursnotiz aus `backend/context/notes/`.
#[derive(Debug, Clone, PartialEq)]
pub struct CourseNote {
    /// Dateiname, z. B. `ownership.md`
    pub file: String,
    /// Titel aus der ersten Überschrift
    pub title: String,
    /// Schlagwörter in Kleinschreibung
    pub keywords: Vec<String>,
    /// Quellenangabe
    pub source: String,
    /// Aktualisierungsstand, z. B. `2026-12-08`
    pub updated: String,
    /// Vollständiger Markdown-Text der Notiz
    pub content: String,
}

/// Quellenangabe einer für die Antwort ausgewählten Notiz.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Source {
    pub file: String,
    pub title: String,
    pub source: String,
    pub updated: String,
}

/// Antworttext des Modells und die Quellen der ausgewählten Notizen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Answer {
    pub text: String,
    pub sources: Vec<Source>,
}
