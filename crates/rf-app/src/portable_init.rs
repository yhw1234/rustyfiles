//! Portable-copy seeding: a fresh copy without `data\settings.toml` yet is pre-filled with one
//! favorite (`D:\Agent`).
//!
//! WHY (the user asked: a portable build should ship with `D:\Agent` already in the topmost "Favorites"
//! sidebar section, so a copy that lands on a USB stick or a fresh PC shows it immediately).
//!
//! The seeding is a no-op when a settings file already exists: `Settings::load` reads and migrates
//! it, and the favorites the user picked there are kept. Only a first start of a fresh copy takes
//! the seed.

use std::io::Write;
use std::path::Path;

/// The folder that a freshly created portable copy puts in the sidebar's Favorites.
pub const SEED_FAV: &str = "D:\\Agent";

/// Pre-seeds `dir` with a `settings.toml` that has `fav_folders = ["D:\Agent"]` (and nothing else, so
/// the next start migrates all the other fields to their defaults).
///
/// Returns `true` when a file was written, `false` when one already existed or the write failed.
pub fn ensure_seeded(dir: &Path) -> bool {
    let target = dir.join("settings.toml");
    if target.exists() {
        return false;
    }
    let _ = std::fs::create_dir_all(dir);
    let mut f = match std::fs::File::create(&target) {
        Ok(f) => f,
        Err(e) => {
            log::warn!("portable_init: cannot create {}: {e}", target.display());
            return false;
        }
    };
    let line = format!("fav_folders = [\"{SEED_FAV}\"]\n");
    match f.write_all(line.as_bytes()) {
        Ok(_) => true,
        Err(e) => {
            log::warn!("portable_init: cannot write {}: {e}", target.display());
            false
        }
    }
}
