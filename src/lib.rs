//! SigmaOS Tauri desktop webview runtime — pure app-discovery model.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

/// A discovered Tauri application (a directory containing `src-tauri/tauri.conf.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TauriApp {
    /// Directory containing the app sources.
    pub root: PathBuf,
    /// Application identifier from tauri.conf.json, when parseable.
    pub identifier: Option<String>,
}

impl TauriApp {
    /// Whether the app has a frontend `dist`/`build` output directory.
    pub fn has_build_output(&self) -> bool {
        ["dist", "build", "out"]
            .iter()
            .any(|d| self.root.join(d).is_dir())
    }

    /// Path to the tauri config file.
    pub fn config_path(&self) -> PathBuf {
        self.root.join("src-tauri").join("tauri.conf.json")
    }
}

/// Scan `dir` (non-recursively) for Tauri apps.
pub fn discover_apps(dir: &Path) -> Vec<TauriApp> {
    let mut apps = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return apps;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let config = path.join("src-tauri").join("tauri.conf.json");
        if config.is_file() {
            let identifier = extract_identifier(&config);
            apps.push(TauriApp {
                root: path,
                identifier,
            });
        }
    }
    apps.sort_by(|a, b| a.root.cmp(&b.root));
    apps
}

fn extract_identifier(config: &Path) -> Option<String> {
    let text = std::fs::read_to_string(config).ok()?;
    // Minimal extraction: find "identifier": "..." without a JSON dependency.
    let key = "\"identifier\"";
    let pos = text.find(key)?;
    let rest = &text[pos + key.len()..];
    let colon = rest.find(':')?;
    let rest = &rest[colon + 1..];
    let start = rest.find('"')? + 1;
    let end = rest[start..].find('"')? + start;
    Some(rest[start..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmpdir() -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "sigmaos-tauri-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_discover_finds_tauri_app_aaa() {
        // Arrange
        let base = tmpdir();
        let app = base.join("myapp");
        fs::create_dir_all(app.join("src-tauri")).unwrap();
        fs::write(
            app.join("src-tauri").join("tauri.conf.json"),
            r#"{"identifier":"com.example.myapp","productName":"MyApp"}"#,
        )
        .unwrap();
        // Act
        let apps = discover_apps(&base);
        // Assert
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].identifier.as_deref(), Some("com.example.myapp"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_discover_ignores_non_tauri_dirs_aaa() {
        // Arrange
        let base = tmpdir();
        fs::create_dir_all(base.join("plain")).unwrap();
        // Act
        let apps = discover_apps(&base);
        // Assert
        assert!(apps.is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_discover_missing_dir_returns_empty_aaa() {
        // Arrange
        let base = PathBuf::from("/nonexistent-sigmaos-tauri-test");
        // Act
        let apps = discover_apps(&base);
        // Assert
        assert!(apps.is_empty());
    }

    #[test]
    fn test_config_path_aaa() {
        // Arrange
        let app = TauriApp {
            root: PathBuf::from("/x"),
            identifier: None,
        };
        // Act
        let p = app.config_path();
        // Assert
        assert!(p.ends_with("src-tauri/tauri.conf.json"));
    }

    #[test]
    fn test_extract_identifier_missing_aaa() {
        // Arrange
        let base = tmpdir();
        let cfg = base.join("tauri.conf.json");
        fs::write(&cfg, r#"{"productName":"NoId"}"#).unwrap();
        // Act & Assert
        assert_eq!(extract_identifier(&cfg), None);
        let _ = fs::remove_dir_all(&base);
    }
}
