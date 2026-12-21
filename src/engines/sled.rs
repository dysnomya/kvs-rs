use crate::KvsEngine;
use crate::Result;
use std::path::PathBuf;

/// Sled
pub struct SledKvsEngine {}

impl SledKvsEngine {
    /// Open the SledKvsEngine at a given path. Return the SledKvsEngine.
    pub fn open(path: impl Into<PathBuf>) -> Result<SledKvsEngine> {
        Ok(SledKvsEngine {})
    }
}

impl KvsEngine for SledKvsEngine {
    fn set(&mut self, key: String, value: String) -> Result<()> {
        Ok(())
    }

    fn get(&mut self, key: String) -> Result<Option<String>> {
        Ok(None)
    }

    fn remove(&mut self, key: String) -> Result<()> {
        Ok(())
    }
}
