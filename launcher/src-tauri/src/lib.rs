use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use tauri::{AppHandle, Emitter};

const REPO: &str = "gustavofvs/monzaire";
const API_LATEST: &str = "https://api.github.com/repos/gustavofvs/monzaire/releases/latest";

#[derive(Deserialize, Debug, Clone)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

#[derive(Deserialize, Debug, Clone)]
struct Release {
    tag_name: String,
    #[serde(default)]
    body: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
struct InstalledMeta {
    version: String,
    platform: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SystemInfo {
    platform_tag: String,
    platform_label: String,
    default_install_dir: String,
    mods_dir: String,
    installed_version: Option<String>,
    has_binary: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ReleaseInfo {
    tag_name: String,
    body: String,
    asset_name: Option<String>,
    asset_size_bytes: u64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ProgressPayload {
    phase: String,
    percent: f32,
    downloaded_mb: f32,
    total_mb: f32,
    speed_mbs: f32,
    done: bool,
    error: Option<String>,
}

#[derive(Serialize, Clone)]
struct LocalMods {
    cars: Vec<String>,
    tracks: Vec<String>,
}

fn platform_tag() -> &'static str {
    if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") { "macos-arm64" } else { "macos-x64" }
    } else if cfg!(target_os = "windows") {
        "windows-x64"
    } else {
        "linux-x64"
    }
}

fn platform_label() -> &'static str {
    match platform_tag() {
        "macos-arm64" => "macOS arm64",
        "macos-x64" => "macOS x64",
        "windows-x64" => "Windows x64",
        _ => "Linux x64",
    }
}

fn default_install_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_default();
        return PathBuf::from(home).join("Applications/Monzaire");
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("Monzaire");
        }
        let profile = std::env::var("USERPROFILE").unwrap_or_default();
        return PathBuf::from(profile).join("AppData").join("Local").join("Monzaire");
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let home = std::env::var("HOME").unwrap_or_default();
        PathBuf::from(home).join(".local/share/monzaire/app")
    }
}

fn user_mods_dir() -> PathBuf {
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

fn resolve_dir(install_dir: Option<String>) -> PathBuf {
    match install_dir {
        Some(d) if !d.trim().is_empty() => PathBuf::from(d.trim()),
        _ => default_install_dir(),
    }
}

fn game_binary(install_dir: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        install_dir.join("monzaire.exe")
    } else {
        install_dir.join("monzaire")
    }
}

fn read_installed(install_dir: &Path) -> Option<InstalledMeta> {
    let text = fs::read_to_string(install_dir.join("version.json")).ok()?;
    serde_json::from_str(&text).ok()
}

fn find_asset(release: &Release) -> Option<ReleaseAsset> {
    let expected = format!("Monzaire-{}", platform_tag());
    release
        .assets
        .iter()
        .find(|a| a.name.starts_with(&expected) && !a.name.contains("Launcher") && (a.name.ends_with(".tar.gz") || a.name.ends_with(".zip")))
        .cloned()
}

fn fetch_latest() -> Result<Release, String> {
    let mut resp = ureq::get(API_LATEST)
        .header("User-Agent", "monzaire-launcher")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Falha ao consultar GitHub ({REPO}): {e}"))?;
    resp.body_mut().read_json::<Release>().map_err(|e| format!("Resposta inválida do GitHub: {e}"))
}

fn fetch_sha256_map(release: &Release) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let Some(asset) = release.assets.iter().find(|a| a.name == "SHA256SUMS.txt") else { return map };
    let Ok(mut resp) = ureq::get(&asset.browser_download_url).header("User-Agent", "monzaire-launcher").call() else { return map };
    let Ok(text) = resp.body_mut().read_to_string() else { return map };
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(hash), Some(name)) = (parts.next(), parts.next()) {
            map.insert(name.trim_start_matches('*').to_string(), hash.to_ascii_lowercase());
        }
    }
    map
}

fn flatten_single_subdir(dir: &Path) -> Result<(), String> {
    if game_binary(dir).exists() {
        return Ok(());
    }
    let entries: Vec<_> = fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().collect();
    if entries.len() == 1 && entries[0].path().is_dir() {
        let nested = entries[0].path();
        if game_binary(&nested).exists() {
            for item in fs::read_dir(&nested).map_err(|e| e.to_string())?.flatten() {
                fs::rename(item.path(), dir.join(item.file_name())).map_err(|e| e.to_string())?;
            }
            let _ = fs::remove_dir_all(&nested);
        }
    }
    Ok(())
}

fn create_shortcut_impl(install_dir: &Path, tag: &str) -> Result<(), String> {
    let bin = game_binary(install_dir);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::PermissionsExt;
        let home = std::env::var("HOME").unwrap_or_default();
        let app_dir = PathBuf::from(home).join("Applications/Monzaire.app");
        let _ = fs::remove_dir_all(&app_dir);
        let macos_dir = app_dir.join("Contents/MacOS");
        fs::create_dir_all(&macos_dir).map_err(|e| e.to_string())?;
        let ver = tag.trim_start_matches('v');
        let plist = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\"><dict>\n\
<key>CFBundleExecutable</key><string>Monzaire</string>\n\
<key>CFBundleIdentifier</key><string>com.monzaire.game</string>\n\
<key>CFBundleName</key><string>Monzaire</string>\n\
<key>CFBundleDisplayName</key><string>Monzaire</string>\n\
<key>CFBundlePackageType</key><string>APPL</string>\n\
<key>CFBundleVersion</key><string>{tag}</string>\n\
<key>CFBundleShortVersionString</key><string>{ver}</string>\n\
<key>NSHighResolutionCapable</key><true/>\n\
</dict></plist>\n"
        );
        fs::write(app_dir.join("Contents/Info.plist"), plist).map_err(|e| e.to_string())?;
        let launcher_sh = macos_dir.join("Monzaire");
        fs::write(&launcher_sh, format!("#!/bin/sh\ncd \"{}\" && exec \"{}\"\n", install_dir.display(), bin.display())).map_err(|e| e.to_string())?;
        let mut perm = fs::metadata(&launcher_sh).map_err(|e| e.to_string())?.permissions();
        perm.set_mode(0o755);
        fs::set_permissions(&launcher_sh, perm).map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        let _ = tag;
        let home = std::env::var("HOME").unwrap_or_default();
        let apps = PathBuf::from(home).join(".local/share/applications");
        fs::create_dir_all(&apps).map_err(|e| e.to_string())?;
        let desktop = format!(
            "[Desktop Entry]\nType=Application\nName=Monzaire\nExec=\"{}\"\nPath=\"{}\"\nCategories=Game;Simulation;\nTerminal=false\n",
            bin.display(),
            install_dir.display()
        );
        fs::write(apps.join("monzaire.desktop"), desktop).map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = tag;
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let lnk = PathBuf::from(profile).join("Desktop").join("Monzaire.lnk");
            let ps = format!(
                "$s=(New-Object -COM WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.Save()",
                lnk.display().to_string().replace('\'', "''"),
                bin.display().to_string().replace('\'', "''"),
                install_dir.display().to_string().replace('\'', "''"),
            );
            let _ = Command::new("powershell")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
                .creation_flags(0x0800_0000)
                .status();
        }
    }
    Ok(())
}

#[tauri::command]
fn get_system_info(install_dir: Option<String>) -> SystemInfo {
    let dir = resolve_dir(install_dir);
    SystemInfo {
        platform_tag: platform_tag().into(),
        platform_label: platform_label().into(),
        default_install_dir: default_install_dir().to_string_lossy().into_owned(),
        mods_dir: user_mods_dir().to_string_lossy().into_owned(),
        installed_version: read_installed(&dir).map(|m| m.version),
        has_binary: game_binary(&dir).exists(),
    }
}

#[tauri::command]
async fn check_latest_release() -> Result<ReleaseInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let rel = fetch_latest()?;
        let asset = find_asset(&rel);
        Ok(ReleaseInfo {
            tag_name: rel.tag_name,
            body: rel.body,
            asset_name: asset.as_ref().map(|a| a.name.clone()),
            asset_size_bytes: asset.as_ref().map(|a| a.size).unwrap_or(0),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_or_update(app: AppHandle, install_dir: Option<String>) -> Result<(), String> {
    let target = resolve_dir(install_dir);
    tauri::async_runtime::spawn_blocking(move || {
        let emit = |p: ProgressPayload| {
            let _ = app.emit("install-progress", p);
        };
        let rel = fetch_latest()?;
        let asset = find_asset(&rel).ok_or_else(|| format!("Pacote não encontrado para {} na release {}", platform_tag(), rel.tag_name))?;
        let sums = fetch_sha256_map(&rel);
        let total = asset.size.max(1);
        let total_mb = total as f32 / 1_048_576.0;

        emit(ProgressPayload { phase: format!("Baixando {}...", asset.name), percent: 2.0, downloaded_mb: 0.0, total_mb, speed_mbs: 0.0, done: false, error: None });

        let tmp_dir = std::env::temp_dir().join("monzaire-launcher");
        fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
        let archive_path = tmp_dir.join(&asset.name);

        let mut resp = ureq::get(&asset.browser_download_url).header("User-Agent", "monzaire-launcher").call().map_err(|e| format!("Falha no download: {e}"))?;
        let mut reader = resp.body_mut().as_reader();
        let mut file = File::create(&archive_path).map_err(|e| e.to_string())?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut done = 0u64;
        let t0 = Instant::now();
        let mut last_emit = Instant::now();

        loop {
            let n = reader.read(&mut buf).map_err(|e| format!("Erro no stream: {e}"))?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            hasher.update(&buf[..n]);
            done += n as u64;
            if last_emit.elapsed().as_millis() >= 60 {
                let dl_mb = done as f32 / 1_048_576.0;
                let speed = dl_mb / t0.elapsed().as_secs_f32().max(0.05);
                let pct = (done as f32 / total as f32 * 84.0).clamp(2.0, 86.0);
                emit(ProgressPayload { phase: "Baixando pacote...".into(), percent: pct, downloaded_mb: dl_mb, total_mb, speed_mbs: speed, done: false, error: None });
                last_emit = Instant::now();
            }
        }
        drop(file);

        if let Some(expected) = sums.get(&asset.name) {
            emit(ProgressPayload { phase: "Verificando integridade SHA-256...".into(), percent: 89.0, downloaded_mb: total_mb, total_mb, speed_mbs: 0.0, done: false, error: None });
            let actual = format!("{:x}", hasher.finalize());
            if &actual != expected {
                let _ = fs::remove_file(&archive_path);
                return Err(format!("SHA-256 inválido para {}", asset.name));
            }
        }

        emit(ProgressPayload { phase: "Extraindo arquivos e criando atalho...".into(), percent: 94.0, downloaded_mb: total_mb, total_mb, speed_mbs: 0.0, done: false, error: None });

        if target.exists() {
            let _ = fs::remove_dir_all(&target);
        }
        fs::create_dir_all(&target).map_err(|e| e.to_string())?;

        if asset.name.ends_with(".tar.gz") {
            let f = File::open(&archive_path).map_err(|e| e.to_string())?;
            let gz = flate2::read::GzDecoder::new(f);
            let mut ar = tar::Archive::new(gz);
            ar.unpack(&target).map_err(|e| format!("Erro extraindo tar.gz: {e}"))?;
        } else if asset.name.ends_with(".zip") {
            let f = File::open(&archive_path).map_err(|e| e.to_string())?;
            let mut za = zip::ZipArchive::new(f).map_err(|e| format!("Erro abrindo zip: {e}"))?;
            for i in 0..za.len() {
                let mut entry = za.by_index(i).map_err(|e| e.to_string())?;
                let Some(enclosed) = entry.enclosed_name().map(PathBuf::from) else { continue };
                let out_path = target.join(enclosed);
                if entry.is_dir() {
                    fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
                } else {
                    if let Some(parent) = out_path.parent() {
                        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    }
                    let mut out = File::create(&out_path).map_err(|e| e.to_string())?;
                    std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
                }
            }
        }
        let _ = fs::remove_file(&archive_path);
        flatten_single_subdir(&target)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for rel in ["monzaire", "runtime/node"] {
                let p = target.join(rel);
                if p.exists() {
                    let mut perm = fs::metadata(&p).map_err(|e| e.to_string())?.permissions();
                    perm.set_mode(0o755);
                    fs::set_permissions(&p, perm).map_err(|e| e.to_string())?;
                }
            }
        }

        let meta = InstalledMeta { version: rel.tag_name.clone(), platform: platform_tag().into() };
        fs::write(target.join("version.json"), serde_json::to_string_pretty(&meta).unwrap_or_default()).map_err(|e| e.to_string())?;
        let _ = create_shortcut_impl(&target, &rel.tag_name);

        emit(ProgressPayload { phase: format!("Monzaire {} pronto!", rel.tag_name), percent: 100.0, downloaded_mb: total_mb, total_mb, speed_mbs: 0.0, done: true, error: None });
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn launch_game(install_dir: Option<String>, car: Option<String>, costura: Option<bool>) -> Result<(), String> {
    let dir = resolve_dir(install_dir);
    let bin = game_binary(&dir);
    if !bin.exists() {
        return Err("Jogo não encontrado. Clique em Baixar primeiro.".into());
    }
    let mut cmd = Command::new(bin);
    cmd.current_dir(&dir);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    if let Some(c) = car {
        cmd.env("MONZAIRE_CAR", c);
    }
    if costura.unwrap_or(false) {
        cmd.env("MONZAIRE_CAR", "m3-g80").env("MONZAIRE_TRACK", "rodovia-anel").env("MONZAIRE_COSTURA", "1");
    }
    cmd.spawn().map_err(|e| format!("Falha ao iniciar Monzaire: {e}"))?;
    Ok(())
}

#[tauri::command]
fn open_mods_folder() -> Result<(), String> {
    let dir = user_mods_dir();
    let _ = fs::create_dir_all(&dir);
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(&dir).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("explorer").arg(&dir).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = Command::new("xdg-open").arg(&dir).spawn();
    Ok(())
}

#[tauri::command]
fn recreate_shortcut(install_dir: Option<String>) -> Result<(), String> {
    let dir = resolve_dir(install_dir);
    let ver = read_installed(&dir).map(|m| m.version).unwrap_or_else(|| "v0.2.0".into());
    create_shortcut_impl(&dir, &ver)
}

#[tauri::command]
fn list_local_mods() -> LocalMods {
    let read_sub = |sub: &str, marker: &str| {
        let mut out = Vec::new();
        if let Ok(rd) = fs::read_dir(user_mods_dir().join(sub)) {
            for e in rd.flatten() {
                if e.path().join(marker).exists() {
                    out.push(e.file_name().to_string_lossy().into_owned());
                }
            }
        }
        out.sort();
        out
    };
    LocalMods {
        cars: read_sub("cars", "car.json"),
        tracks: read_sub("tracks", "track_data.json"),
    }
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_info,
            check_latest_release,
            install_or_update,
            launch_game,
            open_mods_folder,
            recreate_shortcut,
            list_local_mods,
        ])
        .run(tauri::generate_context!())
        .expect("error running Monzaire Launcher");
}
