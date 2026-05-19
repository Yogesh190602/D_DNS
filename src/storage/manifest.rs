use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// A single file in a site, with its SHA-256 and size.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

/// Manifest describing every file in a published site.
/// This is what mirrors fetch from publishers to know what to replicate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub site_name: String,
    pub publisher_node_id: String,
    pub version: u64,
    pub total_size: u64,
    pub files: Vec<FileEntry>,
}

impl Manifest {
    /// Build a manifest by walking a directory.
    pub fn from_directory(
        site_name: &str,
        publisher_node_id: &str,
        version: u64,
        root: &Path,
    ) -> Result<Self> {
        let mut files: Vec<FileEntry> = Vec::new();
        let mut total: u64 = 0;

        let root_buf = root.to_path_buf();
        for entry in WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_entry(move |e| {
                // Never filter the root itself — only descendants.
                e.path() == root_buf || !is_ignored(e.path())
            })
        {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            if !entry.file_type().is_file() {
                continue;
            }
            let abs = entry.path();
            let rel = abs.strip_prefix(root).unwrap_or(abs);
            if rel.to_string_lossy() == ".peerhost-manifest.json" {
                continue;
            }

            let data = std::fs::read(abs)
                .with_context(|| format!("Reading {}", abs.display()))?;
            let mut hasher = Sha256::new();
            hasher.update(&data);
            let hash = hex::encode(hasher.finalize());

            let path_str = rel
                .to_string_lossy()
                .replace('\\', "/")
                .to_string();
            let size = data.len() as u64;
            total += size;

            files.push(FileEntry {
                path: path_str,
                sha256: hash,
                size,
            });
        }

        files.sort_by(|a, b| a.path.cmp(&b.path));

        Ok(Self {
            site_name: site_name.to_string(),
            publisher_node_id: publisher_node_id.to_string(),
            version,
            total_size: total,
            files,
        })
    }

    /// Compute a content hash of this manifest (for version comparison).
    pub fn content_hash(&self) -> String {
        let mut hasher = Sha256::new();
        for f in &self.files {
            hasher.update(f.path.as_bytes());
            hasher.update(b":");
            hasher.update(f.sha256.as_bytes());
            hasher.update(b":");
            hasher.update(f.size.to_le_bytes());
            hasher.update(b"\n");
        }
        hex::encode(hasher.finalize())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&json)?)
    }
}

/// Diff between a local manifest and a remote one — what needs fetching.
#[derive(Debug, Default)]
pub struct ManifestDiff {
    pub to_fetch: Vec<FileEntry>,
    pub to_remove: Vec<String>,
}

impl ManifestDiff {
    pub fn between(local: Option<&Manifest>, remote: &Manifest) -> Self {
        let mut diff = ManifestDiff::default();

        let local_map: std::collections::HashMap<&str, &FileEntry> = local
            .map(|m| m.files.iter().map(|f| (f.path.as_str(), f)).collect())
            .unwrap_or_default();

        for r in &remote.files {
            match local_map.get(r.path.as_str()) {
                Some(l) if l.sha256 == r.sha256 && l.size == r.size => {}
                _ => diff.to_fetch.push(r.clone()),
            }
        }

        if let Some(local_m) = local {
            let remote_set: std::collections::HashSet<&str> =
                remote.files.iter().map(|f| f.path.as_str()).collect();
            for l in &local_m.files {
                if !remote_set.contains(l.path.as_str()) {
                    diff.to_remove.push(l.path.clone());
                }
            }
        }

        diff
    }
}

const IGNORED_NAMES: &[&str] = &[
    ".git", ".gitignore", ".DS_Store", "Thumbs.db",
    "node_modules", "__pycache__", ".venv", "venv",
    ".idea", ".vscode", "target", "dist", "build",
    ".next", ".nuxt", ".peerhost", ".env",
];

fn is_ignored(path: &Path) -> bool {
    let name = match path.file_name().and_then(|n| n.to_str()) {
        Some(n) => n,
        None => return false,
    };
    if IGNORED_NAMES.contains(&name) {
        return true;
    }
    if name.ends_with(".swp") || name.ends_with(".swo") || name.ends_with("~") {
        return true;
    }
    false
}

/// Where mirrors cache replicated site files.
pub fn mirror_site_dir(site_name: &str) -> Result<PathBuf> {
    let base = crate::db::data_dir()?.join("sites").join(site_name);
    std::fs::create_dir_all(&base)?;
    Ok(base)
}

pub fn mirror_manifest_path(site_name: &str) -> Result<PathBuf> {
    Ok(mirror_site_dir(site_name)?.join(".peerhost-manifest.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    #[test]
    fn manifest_roundtrip() {
        let tmp = std::env::temp_dir().join(format!(
            "peerhost-manifest-{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&tmp).unwrap();
        let mut f = fs::File::create(tmp.join("a.txt")).unwrap();
        f.write_all(b"hello").unwrap();
        fs::create_dir(tmp.join("sub")).unwrap();
        let mut f = fs::File::create(tmp.join("sub").join("b.txt")).unwrap();
        f.write_all(b"world").unwrap();

        let m = Manifest::from_directory("test", "node-1", 1, &tmp).unwrap();
        assert_eq!(m.files.len(), 2);
        assert_eq!(m.total_size, 10);

        let h1 = m.content_hash();
        let m2 = Manifest::from_directory("test", "node-1", 1, &tmp).unwrap();
        assert_eq!(h1, m2.content_hash());

        fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn diff_detects_changes() {
        let a = Manifest {
            site_name: "s".into(),
            publisher_node_id: "n".into(),
            version: 1,
            total_size: 6,
            files: vec![
                FileEntry { path: "a".into(), sha256: "h1".into(), size: 3 },
                FileEntry { path: "b".into(), sha256: "h2".into(), size: 3 },
            ],
        };
        let b = Manifest {
            site_name: "s".into(),
            publisher_node_id: "n".into(),
            version: 2,
            total_size: 9,
            files: vec![
                FileEntry { path: "a".into(), sha256: "h1".into(), size: 3 },
                FileEntry { path: "b".into(), sha256: "h2-changed".into(), size: 3 },
                FileEntry { path: "c".into(), sha256: "h3".into(), size: 3 },
            ],
        };
        let diff = ManifestDiff::between(Some(&a), &b);
        assert_eq!(diff.to_fetch.len(), 2);
        assert_eq!(diff.to_remove.len(), 0);
    }
}
