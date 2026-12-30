//! Cross-platform paths for user data (mods, settings, records) and bundled game data (`data/`).
//!
//! Resolution priority always favours user data so locally imported mods override bundled defaults.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Root folder for user-owned settings, records and imported mods.
pub fn user_data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("MONZAIRE_DATA_DIR") {
        let p = PathBuf::from(d);
        if !p.as_os_str().is_empty() {
            return p;
        }
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_default();
        return PathBuf::from(home).join("Library/Application Support/Monzaire");
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(app) = std::env::var("APPDATA") {
            return PathBuf::from(app).join("Monzaire");
        }
        let profile = std::env::var("USERPROFILE").unwrap_or_default();
        return PathBuf::from(profile).join("AppData").join("Roaming").join("Monzaire");
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("monzaire");
            }
        }
        let home = std::env::var("HOME").unwrap_or_default();
        PathBuf::from(home).join(".local/share/monzaire")
    }
}

/// Redistributable `data/` directory shipped next to the executable (or in the repo root during dev).
pub fn bundled_data_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("MONZAIRE_BUNDLED_DATA") {
        let p = PathBuf::from(d);
        if p.is_dir() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join("data");
            if beside.is_dir() {
                return Some(beside);
            }
            let mac_res = dir.join("../Resources/data");
            if mac_res.is_dir() {
                return Some(mac_res);
            }
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    dev.is_dir().then_some(dev)
}

pub fn user_cars_dir() -> PathBuf {
    user_data_dir().join("cars")
}

pub fn bundled_cars_dir() -> Option<PathBuf> {
    bundled_data_dir().map(|d| d.join("cars")).filter(|d| d.is_dir())
}

pub fn user_tracks_dir() -> PathBuf {
    user_data_dir().join("tracks")
}

pub fn bundled_tracks_dir() -> Option<PathBuf> {
    bundled_data_dir().map(|d| d.join("tracks")).filter(|d| d.is_dir())
}

pub fn bundled_rodovia_dir() -> Option<PathBuf> {
    bundled_data_dir().map(|d| d.join("rodovia")).filter(|d| d.is_dir())
}

pub fn settings_path() -> PathBuf {
    user_data_dir().join("settings.json")
}

pub fn records_path() -> PathBuf {
    user_data_dir().join("records.json")
}

pub fn costura_records_path() -> PathBuf {
    user_data_dir().join("costura.json")
}

pub fn hud_dir() -> PathBuf {
    user_data_dir().join("hud")
}

/// Car directory (user override first, then bundled `data/cars/<id>`).
pub fn find_car_dir(id: &str) -> Option<PathBuf> {
    if id.is_empty() || id == "none" {
        return None;
    }
    let user = user_cars_dir().join(id);
    if has_car_files(&user) {
        return Some(user);
    }
    let bundled = bundled_cars_dir()?.join(id);
    has_car_files(&bundled).then_some(bundled)
}

fn has_car_files(dir: &Path) -> bool {
    dir.join("car.json").exists() || dir.join("audio/manifest.json").exists()
}

/// Directory containing the car's `audio/manifest.json` (user override first, then bundled).
pub fn find_car_audio_dir(id: &str) -> Option<PathBuf> {
    if id.is_empty() || id == "none" {
        return None;
    }
    let user = user_cars_dir().join(id).join("audio");
    if user.join("manifest.json").exists() {
        return Some(user);
    }
    let bundled = bundled_cars_dir()?.join(id).join("audio");
    bundled.join("manifest.json").exists().then_some(bundled)
}

/// Directory containing a car's GLB model along with its registered Bevy asset source name.
pub fn find_car_model_dir(id: &str) -> Option<(PathBuf, &'static str)> {
    if id.is_empty() || id == "none" {
        return None;
    }
    let user = user_cars_dir().join(id);
    if user.join("car.glb").exists() {
        return Some((user, "user"));
    }
    let bundled = bundled_cars_dir()?.join(id);
    bundled.join("car.glb").exists().then_some((bundled, "bundled-cars"))
}

/// Track directory (user override first, then bundled `data/tracks/<id>`).
pub fn find_track_dir(id: &str) -> Option<PathBuf> {
    if id.is_empty() || id == "rise" {
        return None;
    }
    let user = user_tracks_dir().join(id);
    if user.join("track_data.json").exists() {
        return Some(user);
    }
    let bundled = bundled_tracks_dir()?.join(id);
    bundled.join("track_data.json").exists().then_some(bundled)
}

/// Track directory containing `track.glb` plus its Bevy asset source name.
pub fn find_track_model_source(id: &str) -> Option<(PathBuf, &'static str)> {
    if id.is_empty() || id == "rise" {
        return None;
    }
    let user = user_tracks_dir().join(id);
    if user.join("track.glb").exists() {
        return Some((user, "tracks"));
    }
    let bundled = bundled_tracks_dir()?.join(id);
    bundled.join("track.glb").exists().then_some((bundled, "bundled-tracks"))
}

/// All available car directories (user overrides bundled), sorted by id.
pub fn all_car_dirs() -> Vec<(String, PathBuf)> {
    let mut map = BTreeMap::new();
    if let Some(dir) = bundled_cars_dir() {
        collect_subdirs(&dir, "car.json", &mut map);
    }
    collect_subdirs(&user_cars_dir(), "car.json", &mut map);
    map.into_iter().collect()
}

/// All available track directories (user overrides bundled), sorted by id.
pub fn all_track_dirs() -> Vec<(String, PathBuf)> {
    let mut map = BTreeMap::new();
    if let Some(dir) = bundled_tracks_dir() {
        collect_subdirs(&dir, "track_data.json", &mut map);
    }
    collect_subdirs(&user_tracks_dir(), "track_data.json", &mut map);
    map.into_iter().collect()
}

fn collect_subdirs(root: &Path, marker: &str, out: &mut BTreeMap<String, PathBuf>) {
    let Ok(rd) = std::fs::read_dir(root) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.join(marker).exists() {
            let id = entry.file_name().to_string_lossy().into_owned();
            out.insert(id, p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_data_resolves_in_workspace() {
        let bundled = bundled_data_dir().expect("bundled data dir should exist in workspace");
        assert!(bundled.join("tracks").exists() || bundled.join("cars").exists());
    }

    #[test]
    fn finds_m3_g80_and_rodovia_anel_when_generated() {
        if bundled_data_dir().is_some_and(|d| d.join("tracks/rodovia-anel/track_data.json").exists()) {
            assert!(find_track_dir("rodovia-anel").is_some());
            assert!(all_track_dirs().iter().any(|(id, _)| id == "rodovia-anel"));
        }
        if bundled_data_dir().is_some_and(|d| d.join("cars/m3-g80/audio/manifest.json").exists()) {
            assert!(find_car_audio_dir("m3-g80").is_some());
        }
    }

    #[test]
    fn all_bundled_cars_have_valid_glb_models() {
        for id in ["lc26", "m3-g80", "lmh-499", "sr3-xxr", "gt3-296"] {
            let found = find_car_model_dir(id);
            assert!(found.is_some(), "expected car.glb for {id}");
            let model = crate::car_model::find(id);
            assert!(model.is_some(), "expected car_model::find({id}) to parse GLB rig cleanly");
        }
    }
}
