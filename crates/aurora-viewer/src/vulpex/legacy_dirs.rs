//! One-time move of Vulpex's folders from the old `KRS\Vulpex` location to
//! `Vulpex\VulpexViewer`, so settings, saved layouts, chat and combat logs,
//! and the cache follow the rename. Runs first in `main`, before anything
//! opens a file there. Nothing is deleted: a folder moves only when the new
//! one does not exist yet.

use std::path::{Path, PathBuf};

/// The folders of the previous organisation name, as `directories` computed
/// them before the rename.
fn old_dirs() -> Option<directories::ProjectDirs> {
    directories::ProjectDirs::from("org", "KRS", "Vulpex")
}

/// Moves `old` to `new` when `old` exists and `new` does not; returns whether
/// it moved. A failure is logged and leaves both folders as they were.
fn move_dir(old: &Path, new: &Path) -> bool {
    if !old.is_dir() || new.exists() {
        return false;
    }
    if let Some(parent) = new.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        log::warn!("cannot create {}: {e}", parent.display());
        return false;
    }
    match std::fs::rename(old, new) {
        Ok(()) => true,
        Err(e) => {
            log::warn!("cannot move {} to {}: {e}", old.display(), new.display());
            false
        }
    }
}

fn pairs(old: &directories::ProjectDirs, new: &directories::ProjectDirs) -> Vec<(PathBuf, PathBuf)> {
    vec![
        (old.config_dir().to_path_buf(), new.config_dir().to_path_buf()),
        (old.data_local_dir().to_path_buf(), new.data_local_dir().to_path_buf()),
        (old.cache_dir().to_path_buf(), new.cache_dir().to_path_buf()),
    ]
}

/// Moves the old config, data and cache folders to their new places.
pub(crate) fn migrate() {
    let (Some(old), Some(new)) = (old_dirs(), vulpex_brand::project_dirs!()) else {
        return;
    };
    for (from, to) in pairs(&old, &new) {
        if move_dir(&from, &to) {
            log::info!("moved {} to {}", from.display(), to.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_an_old_folder_once_and_never_over_a_new_one() {
        let root = std::env::temp_dir().join(format!("vulpex-dirs-{}", std::process::id()));
        let old = root.join("KRS").join("Vulpex");
        let new = root.join("Vulpex").join("VulpexViewer");
        std::fs::create_dir_all(&old).expect("old folder");
        std::fs::write(old.join("settings.json"), "{}").expect("file");
        assert!(move_dir(&old, &new));
        assert!(new.join("settings.json").is_file());
        assert!(!old.exists());
        std::fs::create_dir_all(&old).expect("old again");
        assert!(!move_dir(&old, &new), "an existing new folder is never replaced");
        assert!(old.is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }
}
