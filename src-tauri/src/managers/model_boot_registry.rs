use crate::managers::model_boot_types::{CategoryInstallRecord, ModelCategory};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstallRegistry {
    pub records: HashMap<ModelCategory, CategoryInstallRecord>,
}

#[derive(Debug, Clone)]
pub struct ModelBootRegistry {
    path: PathBuf,
}

impl ModelBootRegistry {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<InstallRegistry> {
        if !self.path.exists() {
            return Ok(InstallRegistry::default());
        }

        let raw = fs::read_to_string(&self.path)?;
        let registry = serde_json::from_str::<InstallRegistry>(&raw).unwrap_or_default();
        Ok(registry)
    }

    pub fn save(&self, registry: &InstallRegistry) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }

        let raw = serde_json::to_string_pretty(registry)?;
        fs::write(&self.path, raw)?;
        Ok(())
    }

    pub fn update_record(&self, record: CategoryInstallRecord) -> Result<()> {
        let mut registry = self.load()?;
        registry.records.insert(record.category.clone(), record);
        self.save(&registry)
    }
}
