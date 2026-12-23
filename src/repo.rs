//! Finding a product's top-level repository (ADR-SMT-019).

use std::path::{Path, PathBuf};

/// The file whose presence marks a top-level repository.
pub const MARKER: &str = "hobsmith/project.toml";

/// Walk up from `start` to the nearest folder holding `hobsmith/project.toml`.
pub fn find_root(start: &Path) -> Option<PathBuf> {
    let mut dir = start.canonicalize().ok()?;
    loop {
        if dir.join(MARKER).is_file() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_root_from_a_subfolder_and_none_outside() {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join("hobsmith")).unwrap();
        std::fs::write(t.path().join(MARKER), "").unwrap();
        std::fs::create_dir_all(t.path().join("a/b")).unwrap();
        let root = t.path().canonicalize().unwrap();
        assert_eq!(find_root(&t.path().join("a/b")), Some(root.clone()));
        assert_eq!(find_root(t.path()), Some(root));
        let other = tempfile::tempdir().unwrap();
        assert_eq!(find_root(other.path()), None);
    }
}
