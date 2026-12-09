//! Gemeinsame Datentypen. Enthält keine Logik für HTTP oder Ollama.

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
