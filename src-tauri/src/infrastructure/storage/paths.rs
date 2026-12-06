use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root: PathBuf,
}

impl AppPaths {
    pub fn ensure(root: PathBuf) -> io::Result<Self> {
        let paths = Self { root };
        fs::create_dir_all(paths.db_dir())?;
        fs::create_dir_all(paths.attachments_dir())?;
        fs::create_dir_all(paths.exports_dir())?;
        fs::create_dir_all(paths.cache_dir())?;
        Ok(paths)
    }

    pub fn db_dir(&self) -> PathBuf {
        self.root.join("db")
    }

    pub fn db_path(&self) -> PathBuf {
        self.db_dir().join("memora.db")
    }

    pub fn files_dir(&self) -> PathBuf {
        self.root.join("files")
    }

    pub fn attachments_dir(&self) -> PathBuf {
        self.files_dir().join("attachments")
    }

    pub fn exports_dir(&self) -> PathBuf {
        self.files_dir().join("exports")
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.root.join("cache")
    }
}

pub fn migrate_legacy_db(root: &Path, db_path: &Path) -> io::Result<()> {
    let legacy = root.join("memora.db");
    if !legacy.exists() || db_path.exists() {
        return Ok(());
    }
    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(&legacy, db_path)?;
    for suffix in ["-wal", "-shm"] {
        let from = root.join(format!("memora.db{suffix}"));
        if from.exists() {
            let to = PathBuf::from(format!("{}{suffix}", db_path.display()));
            let _ = fs::rename(from, to);
        }
    }
    Ok(())
}
