//! Konfiguration aus Umgebungsvariablen und `backend/.env`.

use std::collections::HashMap;
use std::path::Path;

const DEFAULT_OLLAMA_URL: &str = "http://localhost:11434";
const DEFAULT_BIND_ADDR: &str = "127.0.0.1:3000";

#[derive(Debug, PartialEq)]
pub struct Config {
    pub ollama_url: String,
    pub ollama_model: String,
    pub bind_addr: String,
}

/// Lädt die Konfiguration. `env` liefert vorhandene Umgebungsvariablen,
/// sie haben Vorrang vor den Werten aus `env_file`. Die Datei darf fehlen.
pub fn load(env_file: &Path, env: impl Fn(&str) -> Option<String>) -> Result<Config, String> {
    let file = read_env_file(env_file)?;
    let value = |name: &str| env(name).or_else(|| file.get(name).cloned());

    let ollama_model = value("OLLAMA_MODEL")
        .filter(|m| !m.trim().is_empty())
        .ok_or_else(|| {
            format!(
                "OLLAMA_MODEL ist nicht gesetzt. Setze die Umgebungsvariable oder trage \
                 OLLAMA_MODEL=<modell> in {} ein (Vorlage: .env.example).",
                env_file.display()
            )
        })?;

    Ok(Config {
        ollama_url: value("OLLAMA_URL").unwrap_or_else(|| DEFAULT_OLLAMA_URL.into()),
        ollama_model,
        bind_addr: value("BIND_ADDR").unwrap_or_else(|| DEFAULT_BIND_ADDR.into()),
    })
}

fn read_env_file(path: &Path) -> Result<HashMap<String, String>, String> {
    if !path.exists() {
        return Ok(HashMap::new());
    }
    let fail = |e: dotenvy::Error| format!("{} nicht lesbar: {e}", path.display());
    dotenvy::from_path_iter(path)
        .map_err(fail)?
        .collect::<Result<_, _>>()
        .map_err(fail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// Legt eine eigene `.env` je Test im temporären Verzeichnis an.
    fn env_file(name: &str, content: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("codeassistent-{name}-{}.env", std::process::id()));
        fs::write(&path, content).unwrap();
        path
    }

    fn no_env(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn liest_werte_aus_der_datei() {
        let path = env_file("datei", "OLLAMA_URL=http://a:1\nOLLAMA_MODEL=m\nBIND_ADDR=127.0.0.1:9\n");
        let config = load(&path, no_env).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(
            config,
            Config {
                ollama_url: "http://a:1".into(),
                ollama_model: "m".into(),
                bind_addr: "127.0.0.1:9".into(),
            }
        );
    }

    #[test]
    fn umgebungsvariablen_haben_vorrang() {
        let path = env_file("vorrang", "OLLAMA_MODEL=aus-datei\nBIND_ADDR=127.0.0.1:9\n");
        let config = load(&path, |name| (name == "OLLAMA_MODEL").then(|| "aus-umgebung".into())).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(config.ollama_model, "aus-umgebung");
        assert_eq!(config.bind_addr, "127.0.0.1:9");
    }

    #[test]
    fn standardwerte_ohne_datei() {
        let config = load(Path::new("gibt-es-nicht.env"), |name| {
            (name == "OLLAMA_MODEL").then(|| "m".into())
        })
        .unwrap();
        assert_eq!(config.ollama_url, DEFAULT_OLLAMA_URL);
        assert_eq!(config.bind_addr, DEFAULT_BIND_ADDR);
    }

    #[test]
    fn fehlendes_oder_leeres_modell_ist_ein_fehler() {
        for (name, content) in [("fehlt", ""), ("leer", "OLLAMA_MODEL=\n")] {
            let path = env_file(name, content);
            let err = load(&path, no_env).unwrap_err();
            fs::remove_file(path).unwrap();
            assert!(err.contains("OLLAMA_MODEL ist nicht gesetzt"), "{err}");
        }
    }

    #[test]
    fn fehlerhafte_datei_ist_ein_fehler() {
        let path = env_file("kaputt", "das ist keine zuweisung\n");
        let err = load(&path, no_env).unwrap_err();
        fs::remove_file(path).unwrap();
        assert!(err.contains("nicht lesbar"), "{err}");
    }
}
