//! SigmaOS emerge — Emerge package manager wrapper.
//!
//! Delegates to the system's emerge while tracking installations
//! in the SigmaOS state database.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EmergeError {
    #[error("Command failed: {0}")]
    CommandFailed(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Emerge not found: is this a Gentoo system?")]
    EmergeNotFound,
}

/// Package information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    /// Package name.
    pub name: String,
    /// Version.
    pub version: Option<String>,
    /// Slot.
    pub slot: Option<String>,
    /// Whether installed.
    pub installed: bool,
    /// Installation time.
    pub installed_at: Option<DateTime<Utc>>,
}

/// Emerge manager state.
pub struct EmergeManager {
    /// Tracked packages.
    pub packages: HashMap<String, Package>,
    /// State file path.
    pub state_path: PathBuf,
}

impl EmergeManager {
    /// Creates a new manager, loading state if present.
    pub fn new(state_path: PathBuf) -> Result<Self, EmergeError> {
        let mut packages = HashMap::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                packages: Vec<Package>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for pkg in p.packages {
                    packages.insert(pkg.name.clone(), pkg);
                }
            }
        }

        Ok(Self {
            packages,
            state_path,
        })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), EmergeError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            packages: Vec<&'a Package>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            packages: self.packages.values().collect(),
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    /// Checks if emerge is available.
    pub fn check_emerge_available(&self) -> Result<(), EmergeError> {
        let result = Command::new("which").arg("emerge").output()?;
        if !result.status.success() {
            return Err(EmergeError::EmergeNotFound);
        }
        Ok(())
    }

    /// Installs packages.
    pub fn install(&mut self, packages: &[String]) -> Result<(), EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("emerge")
            .arg("--ask")
            .args(packages)
            .output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "emerge install failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        for pkg in packages {
            self.packages.insert(
                pkg.clone(),
                Package {
                    name: pkg.clone(),
                    version: None,
                    slot: None,
                    installed: true,
                    installed_at: Some(Utc::now()),
                },
            );
        }
        Ok(())
    }

    /// Removes packages.
    pub fn remove(&mut self, packages: &[String]) -> Result<(), EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("emerge")
            .arg("--depclean")
            .arg("--ask")
            .args(packages)
            .output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "emerge remove failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        for pkg in packages {
            if let Some(mut p) = self.packages.get_mut(pkg) {
                p.installed = false;
                p.installed_at = None;
            }
        }
        Ok(())
    }

    /// Syncs portage tree.
    pub fn sync(&self) -> Result<(), EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("emerge").arg("--sync").output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "emerge sync failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Updates system.
    pub fn update(&self) -> Result<(), EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("emerge")
            .arg("--sync")
            .arg("--deep")
            .arg("--update")
            .arg("--ask")
            .arg("@world")
            .output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "emerge update failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Searches for packages.
    pub fn search(&self, query: &str) -> Result<String, EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("emerge").arg("--search").arg(query).output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "emerge search failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Shows package info.
    pub fn info(&self, package: &str) -> Result<String, EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("emerge").arg("--info").arg(package).output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "emerge info failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Lists installed packages.
    pub fn list(&self, query: Option<&str>) -> Result<String, EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("qlist").arg("-I").args(query).output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "qlist failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Lists files in a package.
    pub fn files(&self, package: &str) -> Result<String, EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("qlist").arg("-L").arg(package).output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "qlist -L failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Depcleans unused dependencies.
    pub fn depclean(&self) -> Result<(), EmergeError> {
        self.check_emerge_available()?;
        let result = Command::new("emerge")
            .arg("--depclean")
            .arg("--ask")
            .output()?;
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "emerge depclean failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(())
    }

    /// Checks system consistency.
    pub fn check(&self, package: Option<&str>) -> Result<String, EmergeError> {
        self.check_emerge_available()?;
        let result = if let Some(pkg) = package {
            Command::new("qcheck").arg(pkg).output()?
        } else {
            Command::new("emerge").arg("--check").output()?
        };
        if !result.status.success() {
            return Err(EmergeError::CommandFailed(format!(
                "check failed: {}",
                String::from_utf8_lossy(&result.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    }

    /// Gets a tracked package.
    pub fn get_package(&self, name: &str) -> Option<&Package> {
        self.packages.get(name)
    }

    /// Lists tracked packages.
    pub fn list_tracked(&self) -> Vec<&Package> {
        self.packages.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("emerge.json");
        let mgr = EmergeManager::new(path).unwrap();
        assert_eq!(mgr.packages.len(), 0);
    }

    #[test]
    fn test_package_creation() {
        let pkg = Package {
            name: "test".to_string(),
            version: Some("1.0".to_string()),
            slot: Some("0".to_string()),
            installed: true,
            installed_at: Some(Utc::now()),
        };
        assert_eq!(pkg.name, "test");
        assert!(pkg.installed);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("emerge.json");
        let mut mgr = EmergeManager::new(path.clone()).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                slot: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );
        mgr.save().unwrap();

        let loaded = EmergeManager::new(path).unwrap();
        assert_eq!(loaded.packages.len(), 1);
    }

    #[test]
    fn test_remove_tracking() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("emerge.json");
        let mut mgr = EmergeManager::new(path).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                slot: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        mgr.packages.get_mut("test").unwrap().installed = false;
        assert!(!mgr.packages.get("test").unwrap().installed);
    }

    #[test]
    fn test_package_not_installed() {
        let pkg = Package {
            name: "test".to_string(),
            version: None,
            slot: None,
            installed: false,
            installed_at: None,
        };
        assert!(!pkg.installed);
        assert!(pkg.installed_at.is_none());
    }

    #[test]
    fn test_error_display() {
        let err = EmergeError::EmergeNotFound;
        assert!(err.to_string().contains("Emerge not found"));
    }

    #[test]
    fn test_save_creates_directories() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("nested/dir/emerge.json");
        let mgr = EmergeManager::new(path.clone()).unwrap();
        mgr.save().unwrap();
        assert!(path.exists());
    }

    #[test]
    fn test_load_nonexistent_file() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("nonexistent.json");
        let mgr = EmergeManager::new(path).unwrap();
        assert_eq!(mgr.packages.len(), 0);
    }

    #[test]
    fn test_get_package() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("emerge.json");
        let mut mgr = EmergeManager::new(path).unwrap();
        mgr.packages.insert(
            "test".to_string(),
            Package {
                name: "test".to_string(),
                version: None,
                slot: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        assert!(mgr.get_package("test").is_some());
        assert!(mgr.get_package("nonexistent").is_none());
    }

    #[test]
    fn test_list_tracked() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("emerge.json");
        let mut mgr = EmergeManager::new(path).unwrap();
        mgr.packages.insert(
            "test1".to_string(),
            Package {
                name: "test1".to_string(),
                version: None,
                slot: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );
        mgr.packages.insert(
            "test2".to_string(),
            Package {
                name: "test2".to_string(),
                version: None,
                slot: None,
                installed: true,
                installed_at: Some(Utc::now()),
            },
        );

        let tracked = mgr.list_tracked();
        assert_eq!(tracked.len(), 2);
    }
}
