#![forbid(unsafe_code)]
//! SigmaOS Wine integration: manage Wine prefixes and application launches.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WineError {
    #[error("prefix not found: {0}")]
    PrefixNotFound(String),
    #[error("invalid arch: {0}")]
    InvalidArch(String),
    #[error("launch failed: {0}")]
    LaunchFailed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WineArch {
    Win32,
    Win64,
}

impl WineArch {
    pub fn as_str(&self) -> &'static str {
        match self {
            WineArch::Win32 => "win32",
            WineArch::Win64 => "win64",
        }
    }
}

impl std::str::FromStr for WineArch {
    type Err = WineError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "win32" => Ok(WineArch::Win32),
            "win64" => Ok(WineArch::Win64),
            other => Err(WineError::InvalidArch(other.to_string())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WinePrefix {
    pub name: String,
    pub path: PathBuf,
    pub arch: WineArch,
    pub enabled: bool,
}

impl WinePrefix {
    pub fn new(name: &str, path: PathBuf, arch: WineArch) -> Self {
        Self {
            name: name.to_string(),
            path,
            arch,
            enabled: true,
        }
    }

    pub fn disable(&mut self) {
        self.enabled = false;
    }
    pub fn enable(&mut self) {
        self.enabled = true;
    }

    pub fn validate(&self) -> Result<(), WineError> {
        if self.name.is_empty() {
            return Err(WineError::PrefixNotFound("empty name".to_string()));
        }
        Ok(())
    }
}

pub struct WineManager {
    prefixes: Vec<WinePrefix>,
}

impl WineManager {
    pub fn new() -> Self {
        Self {
            prefixes: Vec::new(),
        }
    }

    pub fn add_prefix(&mut self, prefix: WinePrefix) -> Result<(), WineError> {
        prefix.validate()?;
        self.prefixes.push(prefix);
        Ok(())
    }

    pub fn get_prefix(&self, name: &str) -> Result<&WinePrefix, WineError> {
        self.prefixes
            .iter()
            .find(|p| p.name == name)
            .ok_or_else(|| WineError::PrefixNotFound(name.to_string()))
    }

    pub fn list_prefixes(&self) -> &[WinePrefix] {
        &self.prefixes
    }

    pub fn remove_prefix(&mut self, name: &str) -> Result<WinePrefix, WineError> {
        let pos = self
            .prefixes
            .iter()
            .position(|p| p.name == name)
            .ok_or_else(|| WineError::PrefixNotFound(name.to_string()))?;
        Ok(self.prefixes.remove(pos))
    }
}

impl Default for WineManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_add_and_get_prefix_aaa() {
        // Arrange
        let mut mgr = WineManager::new();
        let prefix = WinePrefix::new(
            "default",
            PathBuf::from("/home/user/.wine"),
            WineArch::Win64,
        );
        // Act
        mgr.add_prefix(prefix).unwrap();
        let retrieved = mgr.get_prefix("default").unwrap();
        // Assert
        assert_eq!(retrieved.name, "default");
        assert_eq!(retrieved.arch, WineArch::Win64);
        assert!(retrieved.enabled);
    }

    #[test]
    fn test_remove_prefix_aaa() {
        // Arrange
        let mut mgr = WineManager::new();
        mgr.add_prefix(WinePrefix::new(
            "gaming",
            PathBuf::from("/home/.wine-gaming"),
            WineArch::Win32,
        ))
        .unwrap();
        // Act
        let removed = mgr.remove_prefix("gaming").unwrap();
        // Assert
        assert_eq!(removed.name, "gaming");
        assert!(mgr.list_prefixes().is_empty());
    }

    #[test]
    fn test_invalid_arch_aaa() {
        // Arrange
        let arch_str = "win128";
        // Act
        let result = WineArch::from_str(arch_str);
        // Assert
        assert!(matches!(result, Err(WineError::InvalidArch(_))));
    }

    #[test]
    fn test_prefix_not_found_aaa() {
        // Arrange
        let mgr = WineManager::new();
        // Act
        let result = mgr.get_prefix("nonexistent");
        // Assert
        assert!(matches!(result, Err(WineError::PrefixNotFound(_))));
    }

    #[test]
    fn test_arch_string_roundtrip_aaa() {
        // Arrange / Act / Assert
        assert_eq!(WineArch::from_str("win32").unwrap(), WineArch::Win32);
        assert_eq!(WineArch::from_str("win64").unwrap(), WineArch::Win64);
        assert_eq!(WineArch::Win32.as_str(), "win32");
        assert_eq!(WineArch::Win64.as_str(), "win64");
    }

    #[test]
    fn test_disable_enable_prefix_aaa() {
        // Arrange
        let mut p = WinePrefix::new("gaming", PathBuf::from("/tmp/wine"), WineArch::Win64);
        // Act
        p.disable();
        // Assert
        assert!(!p.enabled);
        // Act
        p.enable();
        // Assert
        assert!(p.enabled);
    }

    #[test]
    fn test_remove_nonexistent_prefix_aaa() {
        // Arrange
        let mut mgr = WineManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.remove_prefix("ghost"),
            Err(WineError::PrefixNotFound(_))
        ));
    }

    #[test]
    fn test_add_empty_name_prefix_rejected_aaa() {
        // Arrange
        let mut mgr = WineManager::new();
        let p = WinePrefix::new("", PathBuf::from("/tmp"), WineArch::Win64);
        // Act / Assert
        assert!(mgr.add_prefix(p).is_err());
    }

    #[test]
    fn test_multiple_prefixes_listed_aaa() {
        // Arrange
        let mut mgr = WineManager::new();
        mgr.add_prefix(WinePrefix::new(
            "default",
            PathBuf::from("/a"),
            WineArch::Win64,
        ))
        .unwrap();
        mgr.add_prefix(WinePrefix::new(
            "work",
            PathBuf::from("/b"),
            WineArch::Win32,
        ))
        .unwrap();
        // Act / Assert
        assert_eq!(mgr.list_prefixes().len(), 2);
        assert_eq!(mgr.get_prefix("work").unwrap().arch, WineArch::Win32);
    }
}
