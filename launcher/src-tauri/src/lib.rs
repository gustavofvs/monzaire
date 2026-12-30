use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

const REPO: &str = "gustavofvs/monzaire";
const API_LATEST: &str = "https://api.github.com/repos/gustavofvs/monzaire/releases/latest";
const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");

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

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
struct ReleaseManifest {
    #[serde(default)]
    launcher_version: Option<String>,
    #[serde(default)]
    launcher_assets: HashMap<String, ManifestAsset>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct ManifestAsset {
    name: String,
    #[serde(default)]
    sha256: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
struct InstalledMeta {
    version: String,
    platform: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
struct LauncherMeta {
    version: String,
    asset_sha256: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SystemInfo {
    platform_tag: String,
    platform_label: String,
    launcher_version: String,
    default_install_dir: String,
    mods_dir: String,
    installed_version: Option<String>,
    has_binary: bool,
    graphics_quality: i32,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ReleaseInfo {
    tag_name: String,
    body: String,
    asset_name: Option<String>,
    asset_size_bytes: u64,
    launcher_version: String,
    latest_launcher_version: String,
    launcher_update_available: bool,
    launcher_asset_name: Option<String>,
    launcher_asset_size_bytes: u64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ProgressPayload {
    phase: String,
    step: String,
    percent: f32,
    downloaded_mb: f32,
    total_mb: f32,
    speed_mbs: f32,
    done: bool,
    launcher_restarting: bool,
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
        "macos-arm64" => "macOS Apple Silicon",
        "macos-x64" => "macOS Intel",
        "windows-x64" => "Windows x64",
        _ => "Linux x64",
    }
}

fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v').split('-').next().unwrap_or("");
    let mut parts = clean.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

fn is_newer_version(current: &str, candidate: &str) -> bool {
    parse_semver(candidate) > parse_semver(current)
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

fn launcher_meta_path() -> PathBuf {
    user_mods_dir().join("launcher-meta.json")
}

fn read_launcher_meta() -> Option<LauncherMeta> {
    let text = fs::read_to_string(launcher_meta_path()).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_launcher_meta(meta: &LauncherMeta) {
    let path = launcher_meta_path();
    if let Some(p) = path.parent() {
        let _ = fs::create_dir_all(p);
    }
    let _ = fs::write(path, serde_json::to_string_pretty(meta).unwrap_or_default());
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

fn read_graphics_quality() -> i32 {
    let path = user_mods_dir().join("settings.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["quality"].as_i64())
        .map(|q| q as i32)
        .unwrap_or(3)
}

fn find_asset(release: &Release) -> Option<ReleaseAsset> {
    let expected = format!("Monzaire-{}", platform_tag());
    release
        .assets
        .iter()
        .find(|a| a.name.starts_with(&expected) && !a.name.contains("Launcher") && (a.name.ends_with(".tar.gz") || a.name.ends_with(".zip")))
        .cloned()
}

fn find_launcher_asset_for(release: &Release, plat: &str, manifest: Option<&ReleaseManifest>) -> Option<ReleaseAsset> {
    if let Some(m) = manifest {
        if let Some(ma) = m.launcher_assets.get(plat) {
            if let Some(found) = release.assets.iter().find(|a| a.name == ma.name) {
                return Some(found.clone());
            }
        }
    }
    let prefix = format!("Monzaire-Launcher-{plat}");
    if plat.starts_with("macos") {
        release
            .assets
            .iter()
            .find(|a| a.name.starts_with(&prefix) && a.name.ends_with(".app.tar.gz"))
            .or_else(|| release.assets.iter().find(|a| a.name.starts_with(&prefix) && a.name.ends_with(".dmg")))
            .cloned()
    } else if plat.starts_with("windows") {
        release
            .assets
            .iter()
            .find(|a| a.name.starts_with(&prefix) && a.name.ends_with(".exe"))
            .cloned()
    } else {
        let exe_writable = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| fs::metadata(d).map(|m| !m.permissions().readonly()).unwrap_or(false)))
            .unwrap_or(true);
        if exe_writable {
            release
                .assets
                .iter()
                .find(|a| a.name.starts_with(&prefix) && a.name.ends_with(".tar.gz"))
                .or_else(|| release.assets.iter().find(|a| a.name.starts_with(&prefix) && a.name.ends_with(".deb")))
                .cloned()
        } else {
            release
                .assets
                .iter()
                .find(|a| a.name.starts_with(&prefix) && a.name.ends_with(".deb"))
                .or_else(|| release.assets.iter().find(|a| a.name.starts_with(&prefix) && a.name.ends_with(".tar.gz")))
                .cloned()
        }
    }
}

fn fetch_latest() -> Result<Release, String> {
    let mut resp = ureq::get(API_LATEST)
        .header("User-Agent", "monzaire-launcher")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Falha ao consultar GitHub ({REPO}): {e}"))?;
    resp.body_mut().read_json::<Release>().map_err(|e| format!("Resposta inválida do GitHub: {e}"))
}

fn fetch_manifest(release: &Release) -> Option<ReleaseManifest> {
    let asset = release.assets.iter().find(|a| a.name == "manifest.json")?;
    let mut resp = ureq::get(&asset.browser_download_url).header("User-Agent", "monzaire-launcher").call().ok()?;
    resp.body_mut().read_json::<ReleaseManifest>().ok()
}

fn fetch_sha256_map(release: &Release) -> HashMap<String, String> {
    let mut map = HashMap::new();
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

fn should_update_launcher(
    release: &Release,
    manifest: Option<&ReleaseManifest>,
    sums: &HashMap<String, String>,
    launcher_asset: Option<&ReleaseAsset>,
) -> (String, bool) {
    let latest_ver = manifest
        .and_then(|m| m.launcher_version.clone())
        .unwrap_or_else(|| release.tag_name.trim_start_matches('v').to_string());
    let Some(asset) = launcher_asset else {
        return (latest_ver, false);
    };
    if is_newer_version(LAUNCHER_VERSION, &latest_ver) {
        return (latest_ver, true);
    }
    // Same version tag: also detect if the published launcher binary hash changed compared to last self-update
    if parse_semver(&latest_ver) == parse_semver(LAUNCHER_VERSION) {
        let remote_hash = manifest
            .and_then(|m| m.launcher_assets.get(platform_tag()))
            .and_then(|a| a.sha256.clone())
            .or_else(|| sums.get(&asset.name).cloned());
        if let (Some(remote), Some(meta)) = (remote_hash, read_launcher_meta()) {
            if let Some(local) = meta.asset_sha256 {
                if !remote.eq_ignore_ascii_case(&local) {
                    return (latest_ver, true);
                }
            }
        }
    }
    (latest_ver, false)
}

fn download_verified<F>(
    asset: &ReleaseAsset,
    sums: &HashMap<String, String>,
    dest: &Path,
    mut on_progress: F,
) -> Result<String, String>
where
    F: FnMut(u64, u64, f32),
{
    let total = asset.size.max(1);
    let mut resp = ureq::get(&asset.browser_download_url)
        .header("User-Agent", "monzaire-launcher")
        .call()
        .map_err(|e| format!("Falha no download de {}: {e}", asset.name))?;
    let mut reader = resp.body_mut().as_reader();
    let mut file = File::create(dest).map_err(|e| e.to_string())?;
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
            let speed = (done as f32 / 1_048_576.0) / t0.elapsed().as_secs_f32().max(0.05);
            on_progress(done, total, speed);
            last_emit = Instant::now();
        }
    }
    drop(file);
    let actual = format!("{:x}", hasher.finalize());
    if let Some(expected) = sums.get(&asset.name) {
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = fs::remove_file(dest);
            return Err(format!("Verificação SHA-256 falhou para {}", asset.name));
        }
    }
    Ok(actual)
}

#[cfg(target_os = "macos")]
fn resolve_current_macos_app(exe: &Path) -> PathBuf {
    for ancestor in exe.ancestors() {
        if ancestor.extension().and_then(|e| e.to_str()) == Some("app") {
            return ancestor.to_path_buf();
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join("Applications/Monzaire Launcher.app")
}

/// Apply a downloaded Launcher update atomically and schedule restart after the current process exits.
fn apply_launcher_update_and_relaunch(
    asset_name: &str,
    downloaded_path: &Path,
    new_version: &str,
    sha256: &str,
) -> Result<(), String> {
    write_launcher_meta(&LauncherMeta {
        version: new_version.to_string(),
        asset_sha256: Some(sha256.to_string()),
    });

    let pid = std::process::id();

    #[cfg(target_os = "macos")]
    {
        let stage_dir = std::env::temp_dir().join(format!("monzaire-launcher-stage-{pid}"));
        let _ = fs::remove_dir_all(&stage_dir);
        fs::create_dir_all(&stage_dir).map_err(|e| e.to_string())?;

        if asset_name.ends_with(".tar.gz") {
            let f = File::open(downloaded_path).map_err(|e| e.to_string())?;
            let gz = flate2::read::GzDecoder::new(f);
            let mut ar = tar::Archive::new(gz);
            ar.unpack(&stage_dir).map_err(|e| format!("Falha ao extrair Launcher macOS: {e}"))?;
        } else if asset_name.ends_with(".dmg") {
            let mnt = stage_dir.join("mnt");
            fs::create_dir_all(&mnt).map_err(|e| e.to_string())?;
            let st = Command::new("hdiutil")
                .args(["attach", "-nobrowse", "-readonly", "-quiet", "-mountpoint"])
                .arg(&mnt)
                .arg(downloaded_path)
                .status()
                .map_err(|e| format!("Falha ao montar DMG do Launcher: {e}"))?;
            if !st.success() {
                return Err("Não foi possível montar o DMG do novo Launcher.".into());
            }
            let found = fs::read_dir(&mnt)
                .ok()
                .and_then(|rd| rd.flatten().find(|e| e.path().extension().and_then(|x| x.to_str()) == Some("app")).map(|e| e.path()));
            let copy_res = if let Some(src_app) = found {
                let dst_app = stage_dir.join("Monzaire Launcher.app");
                Command::new("ditto").arg(&src_app).arg(&dst_app).status().map_err(|e| e.to_string())
            } else {
                Err("Bundle .app não encontrado dentro do DMG.".into())
            };
            let _ = Command::new("hdiutil").args(["detach", "-quiet"]).arg(&mnt).status();
            let st2 = copy_res?;
            if !st2.success() {
                return Err("Falha ao copiar o novo Monzaire Launcher.app.".into());
            }
        } else {
            return Err(format!("Formato de atualização macOS não suportado: {asset_name}"));
        }

        let staged_app = fs::read_dir(&stage_dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .find(|e| e.path().extension().and_then(|x| x.to_str()) == Some("app"))
            .map(|e| e.path())
            .ok_or_else(|| "Monzaire Launcher.app não encontrado no pacote baixado.".to_string())?;

        let cur_exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let target_app = resolve_current_macos_app(&cur_exe);
        let script_path = std::env::temp_dir().join(format!("monzaire-selfupdate-{pid}.sh"));
        let esc = |p: &Path| p.to_string_lossy().replace('\'', "'\\''");
        let script = format!(
            "#!/bin/sh\n\
PID={pid}\n\
i=0\n\
while kill -0 $PID 2>/dev/null && [ $i -lt 75 ]; do sleep 0.2; i=$((i+1)); done\n\
TARGET='{target}'\n\
STAGED='{staged}'\n\
BACKUP=\"${{TARGET}}.old\"\n\
mkdir -p \"$(dirname \"$TARGET\")\"\n\
rm -rf \"$BACKUP\" 2>/dev/null || true\n\
if [ -d \"$TARGET\" ]; then mv \"$TARGET\" \"$BACKUP\" 2>/dev/null || rm -rf \"$TARGET\"; fi\n\
if mv \"$STAGED\" \"$TARGET\" 2>/dev/null; then\n\
  rm -rf \"$BACKUP\" 2>/dev/null || true\n\
  xattr -cr \"$TARGET\" 2>/dev/null || true\n\
  open -n \"$TARGET\"\n\
else\n\
  [ -d \"$BACKUP\" ] && mv \"$BACKUP\" \"$TARGET\" 2>/dev/null || true\n\
  open -n \"$STAGED\"\n\
fi\n\
rm -rf '{stage_dir}' '{dl}' '{script}' 2>/dev/null || true\n",
            target = esc(&target_app),
            staged = esc(&staged_app),
            stage_dir = esc(&stage_dir),
            dl = esc(downloaded_path),
            script = esc(&script_path),
        );
        fs::write(&script_path, script).map_err(|e| e.to_string())?;
        use std::os::unix::fs::PermissionsExt;
        let mut perm = fs::metadata(&script_path).map_err(|e| e.to_string())?.permissions();
        perm.set_mode(0o755);
        fs::set_permissions(&script_path, perm).map_err(|e| e.to_string())?;
        Command::new("/bin/sh")
            .arg(&script_path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("Falha ao iniciar atualizador do Launcher: {e}"))?;
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = asset_name;
        let cur_exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let ps = format!(
            "Wait-Process -Id {pid} -Timeout 15 -ErrorAction SilentlyContinue; \
             Start-Process -FilePath '{inst}' -ArgumentList '/S' -Wait; \
             Start-Sleep -Milliseconds 400; \
             if (Test-Path '{exe}') {{ Start-Process -FilePath '{exe}' }}; \
             Remove-Item -Force '{inst}' -ErrorAction SilentlyContinue",
            inst = downloaded_path.display().to_string().replace('\'', "''"),
            exe = cur_exe.display().to_string().replace('\'', "''"),
        );
        Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| format!("Falha ao iniciar instalador silencioso do Launcher: {e}"))?;
        return Ok(());
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let cur_exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let stage_dir = std::env::temp_dir().join(format!("monzaire-launcher-stage-{pid}"));
        let _ = fs::remove_dir_all(&stage_dir);
        fs::create_dir_all(&stage_dir).map_err(|e| e.to_string())?;
        let script_path = std::env::temp_dir().join(format!("monzaire-selfupdate-{pid}.sh"));
        let esc = |p: &Path| p.to_string_lossy().replace('\'', "'\\''");
        let script = if asset_name.ends_with(".tar.gz") {
            let f = File::open(downloaded_path).map_err(|e| e.to_string())?;
            let gz = flate2::read::GzDecoder::new(f);
            let mut ar = tar::Archive::new(gz);
            ar.unpack(&stage_dir).map_err(|e| format!("Falha ao extrair Launcher Linux: {e}"))?;
            let new_bin = walk_find_bin(&stage_dir, "monzaire-launcher")
                .ok_or_else(|| "Binário monzaire-launcher não encontrado no pacote.".to_string())?;
            format!(
                "#!/bin/sh\n\
PID={pid}\n\
i=0\n\
while kill -0 $PID 2>/dev/null && [ $i -lt 75 ]; do sleep 0.2; i=$((i+1)); done\n\
mv -f '{new_bin}' '{cur_exe}' && chmod +x '{cur_exe}'\n\
nohup '{cur_exe}' >/dev/null 2>&1 &\n\
rm -rf '{stage_dir}' '{dl}' '{script}' 2>/dev/null || true\n",
                new_bin = esc(&new_bin),
                cur_exe = esc(&cur_exe),
                stage_dir = esc(&stage_dir),
                dl = esc(downloaded_path),
                script = esc(&script_path),
            )
        } else {
            format!(
                "#!/bin/sh\n\
PID={pid}\n\
i=0\n\
while kill -0 $PID 2>/dev/null && [ $i -lt 75 ]; do sleep 0.2; i=$((i+1)); done\n\
pkexec dpkg -i '{dl}' || true\n\
nohup monzaire-launcher >/dev/null 2>&1 &\n\
rm -rf '{stage_dir}' '{dl}' '{script}' 2>/dev/null || true\n",
                dl = esc(downloaded_path),
                stage_dir = esc(&stage_dir),
                script = esc(&script_path),
            )
        };
        fs::write(&script_path, script).map_err(|e| e.to_string())?;
        use std::os::unix::fs::PermissionsExt;
        let mut perm = fs::metadata(&script_path).map_err(|e| e.to_string())?.permissions();
        perm.set_mode(0o755);
        fs::set_permissions(&script_path, perm).map_err(|e| e.to_string())?;
        Command::new("/bin/sh")
            .arg(&script_path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("Falha ao iniciar atualizador Linux: {e}"))?;
        Ok(())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn walk_find_bin(dir: &Path, name: &str) -> Option<PathBuf> {
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        if p.is_file() && p.file_name().and_then(|n| n.to_str()) == Some(name) {
            return Some(p);
        }
        if p.is_dir() {
            if let Some(found) = walk_find_bin(&p, name) {
                return Some(found);
            }
        }
    }
    None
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
        launcher_version: LAUNCHER_VERSION.into(),
        default_install_dir: default_install_dir().to_string_lossy().into_owned(),
        mods_dir: user_mods_dir().to_string_lossy().into_owned(),
        installed_version: read_installed(&dir).map(|m| m.version),
        has_binary: game_binary(&dir).exists(),
        graphics_quality: read_graphics_quality(),
    }
}

#[tauri::command]
fn set_graphics_quality(quality: i32) -> Result<(), String> {
    let q = quality.clamp(0, 4);
    let dir = user_mods_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("settings.json");
    let mut val: serde_json::Value = fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if !val.is_object() {
        val = serde_json::json!({});
    }
    val["quality"] = serde_json::json!(q);
    if q == 4 {
        val["shadowQ"] = serde_json::json!(4);
        val["aa"] = serde_json::json!(2);
        val["bloom"] = serde_json::json!(true);
        val["motionBlur"] = serde_json::json!(true);
        val["reflections"] = serde_json::json!(true);
        val["fog"] = serde_json::json!(true);
        val["speedFx"] = serde_json::json!(true);
    }
    fs::write(path, serde_json::to_string_pretty(&val).unwrap_or_default()).map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_latest_release() -> Result<ReleaseInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let rel = fetch_latest()?;
        let manifest = fetch_manifest(&rel);
        let sums = fetch_sha256_map(&rel);
        let asset = find_asset(&rel);
        let launcher_asset = find_launcher_asset_for(&rel, platform_tag(), manifest.as_ref());
        let (latest_launcher_version, launcher_update_available) =
            should_update_launcher(&rel, manifest.as_ref(), &sums, launcher_asset.as_ref());

        Ok(ReleaseInfo {
            tag_name: rel.tag_name,
            body: rel.body,
            asset_name: asset.as_ref().map(|a| a.name.clone()),
            asset_size_bytes: asset.as_ref().map(|a| a.size).unwrap_or(0),
            launcher_version: LAUNCHER_VERSION.into(),
            latest_launcher_version,
            launcher_update_available,
            launcher_asset_name: launcher_asset.as_ref().map(|a| a.name.clone()),
            launcher_asset_size_bytes: launcher_asset.as_ref().map(|a| a.size).unwrap_or(0),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn update_launcher_only(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let emit = |p: ProgressPayload| {
            let _ = app.emit("install-progress", p);
        };
        let rel = fetch_latest()?;
        let manifest = fetch_manifest(&rel);
        let sums = fetch_sha256_map(&rel);
        let launcher_asset = find_launcher_asset_for(&rel, platform_tag(), manifest.as_ref())
            .ok_or_else(|| format!("Pacote do Launcher não encontrado para {} na release {}", platform_tag(), rel.tag_name))?;
        let latest_ver = manifest
            .as_ref()
            .and_then(|m| m.launcher_version.clone())
            .unwrap_or_else(|| rel.tag_name.trim_start_matches('v').to_string());
        let total_mb = launcher_asset.size.max(1) as f32 / 1_048_576.0;

        let tmp_dir = std::env::temp_dir().join("monzaire-launcher");
        fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
        let dl_path = tmp_dir.join(&launcher_asset.name);

        emit(ProgressPayload {
            phase: format!("Baixando novo Launcher v{latest_ver}..."),
            step: "launcher".into(),
            percent: 5.0,
            downloaded_mb: 0.0,
            total_mb,
            speed_mbs: 0.0,
            done: false,
            launcher_restarting: false,
            error: None,
        });

        let sha = download_verified(&launcher_asset, &sums, &dl_path, |done, total, speed| {
            let pct = (done as f32 / total as f32 * 82.0).clamp(5.0, 87.0);
            emit(ProgressPayload {
                phase: format!("Baixando Launcher v{latest_ver}..."),
                step: "launcher".into(),
                percent: pct,
                downloaded_mb: done as f32 / 1_048_576.0,
                total_mb,
                speed_mbs: speed,
                done: false,
                launcher_restarting: false,
                error: None,
            });
        })?;

        emit(ProgressPayload {
            phase: "Verificado SHA-256 · Aplicando novo Launcher...".into(),
            step: "launcher".into(),
            percent: 94.0,
            downloaded_mb: total_mb,
            total_mb,
            speed_mbs: 0.0,
            done: false,
            launcher_restarting: false,
            error: None,
        });

        apply_launcher_update_and_relaunch(&launcher_asset.name, &dl_path, &latest_ver, &sha)?;

        emit(ProgressPayload {
            phase: format!("Launcher v{latest_ver} aplicado! Reiniciando..."),
            step: "done".into(),
            percent: 100.0,
            downloaded_mb: total_mb,
            total_mb,
            speed_mbs: 0.0,
            done: true,
            launcher_restarting: true,
            error: None,
        });
        std::thread::sleep(Duration::from_millis(550));
        app.exit(0);
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_or_update(
    app: AppHandle,
    install_dir: Option<String>,
    auto_update_launcher: Option<bool>,
) -> Result<(), String> {
    let target = resolve_dir(install_dir);
    let allow_launcher = auto_update_launcher.unwrap_or(true);
    tauri::async_runtime::spawn_blocking(move || {
        let emit = |p: ProgressPayload| {
            let _ = app.emit("install-progress", p);
        };
        let rel = fetch_latest()?;
        let manifest = fetch_manifest(&rel);
        let sums = fetch_sha256_map(&rel);
        let asset = find_asset(&rel)
            .ok_or_else(|| format!("Pacote não encontrado para {} na release {}", platform_tag(), rel.tag_name))?;
        let launcher_asset = find_launcher_asset_for(&rel, platform_tag(), manifest.as_ref());
        let (latest_launcher_ver, want_launcher_update) =
            should_update_launcher(&rel, manifest.as_ref(), &sums, launcher_asset.as_ref());
        let do_launcher = allow_launcher && want_launcher_update && launcher_asset.is_some();

        let game_pct_cap = if do_launcher { 76.0 } else { 96.0 };
        let total_mb = asset.size.max(1) as f32 / 1_048_576.0;

        emit(ProgressPayload {
            phase: format!("Baixando {}...", asset.name),
            step: "game".into(),
            percent: 2.0,
            downloaded_mb: 0.0,
            total_mb,
            speed_mbs: 0.0,
            done: false,
            launcher_restarting: false,
            error: None,
        });

        let tmp_dir = std::env::temp_dir().join("monzaire-launcher");
        fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
        let archive_path = tmp_dir.join(&asset.name);

        let dl_cap = game_pct_cap - 10.0;
        let _ = download_verified(&asset, &sums, &archive_path, |done, total, speed| {
            let pct = (done as f32 / total as f32 * dl_cap).clamp(2.0, dl_cap);
            emit(ProgressPayload {
                phase: format!("Baixando Monzaire {}...", rel.tag_name),
                step: "game".into(),
                percent: pct,
                downloaded_mb: done as f32 / 1_048_576.0,
                total_mb,
                speed_mbs: speed,
                done: false,
                launcher_restarting: false,
                error: None,
            });
        })?;

        emit(ProgressPayload {
            phase: "Integridade SHA-256 validada · Extraindo jogo...".into(),
            step: "verify".into(),
            percent: game_pct_cap - 4.0,
            downloaded_mb: total_mb,
            total_mb,
            speed_mbs: 0.0,
            done: false,
            launcher_restarting: false,
            error: None,
        });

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
            for rel_bin in ["monzaire", "runtime/node"] {
                let p = target.join(rel_bin);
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

        // If the Launcher itself changed in this release, download, verify SHA-256, swap & restart cleanly!
        if do_launcher {
            if let Some(la) = launcher_asset {
                let la_mb = la.size.max(1) as f32 / 1_048_576.0;
                let la_path = tmp_dir.join(&la.name);
                emit(ProgressPayload {
                    phase: format!("Launcher mudou · Baixando v{latest_launcher_ver}..."),
                    step: "launcher".into(),
                    percent: 78.0,
                    downloaded_mb: 0.0,
                    total_mb: la_mb,
                    speed_mbs: 0.0,
                    done: false,
                    launcher_restarting: false,
                    error: None,
                });
                let sha = download_verified(&la, &sums, &la_path, |done, total, speed| {
                    let pct = 78.0 + (done as f32 / total as f32 * 16.0).clamp(0.0, 16.0);
                    emit(ProgressPayload {
                        phase: format!("Atualizando Monzaire Launcher para v{latest_launcher_ver}..."),
                        step: "launcher".into(),
                        percent: pct,
                        downloaded_mb: done as f32 / 1_048_576.0,
                        total_mb: la_mb,
                        speed_mbs: speed,
                        done: false,
                        launcher_restarting: false,
                        error: None,
                    });
                })?;

                emit(ProgressPayload {
                    phase: format!("Aplicando Launcher v{latest_launcher_ver} e reiniciando..."),
                    step: "launcher".into(),
                    percent: 97.0,
                    downloaded_mb: la_mb,
                    total_mb: la_mb,
                    speed_mbs: 0.0,
                    done: false,
                    launcher_restarting: true,
                    error: None,
                });

                apply_launcher_update_and_relaunch(&la.name, &la_path, &latest_launcher_ver, &sha)?;
                emit(ProgressPayload {
                    phase: format!("Monzaire {} e Launcher v{latest_launcher_ver} prontos! Reiniciando...", rel.tag_name),
                    step: "done".into(),
                    percent: 100.0,
                    downloaded_mb: la_mb,
                    total_mb: la_mb,
                    speed_mbs: 0.0,
                    done: true,
                    launcher_restarting: true,
                    error: None,
                });
                std::thread::sleep(Duration::from_millis(600));
                app.exit(0);
                return Ok(());
            }
        }

        emit(ProgressPayload {
            phase: format!("Monzaire {} instalado e pronto!", rel.tag_name),
            step: "done".into(),
            percent: 100.0,
            downloaded_mb: total_mb,
            total_mb,
            speed_mbs: 0.0,
            done: true,
            launcher_restarting: false,
            error: None,
        });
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
    let ver = read_installed(&dir).map(|m| m.version).unwrap_or_else(|| format!("v{LAUNCHER_VERSION}"));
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
            set_graphics_quality,
            check_latest_release,
            install_or_update,
            update_launcher_only,
            launch_game,
            open_mods_folder,
            recreate_shortcut,
            list_local_mods,
        ])
        .run(tauri::generate_context!())
        .expect("error running Monzaire Launcher");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_v_prefix_and_prerelease() {
        assert!(is_newer_version("0.2.0", "0.3.0"));
        assert!(is_newer_version("0.2.0", "v0.2.1"));
        assert!(is_newer_version("0.9.0", "0.10.0"));
        assert!(!is_newer_version("0.3.0", "v0.3.0"));
        assert!(!is_newer_version("0.3.0", "0.2.9"));
    }

    #[test]
    fn selects_best_launcher_asset_per_platform() {
        let rel = Release {
            tag_name: "v0.3.0".into(),
            body: String::new(),
            assets: vec![
                ReleaseAsset { name: "Monzaire-Launcher-macos-arm64.dmg".into(), browser_download_url: "u1".into(), size: 10 },
                ReleaseAsset { name: "Monzaire-Launcher-macos-arm64.app.tar.gz".into(), browser_download_url: "u2".into(), size: 12 },
                ReleaseAsset { name: "Monzaire-Launcher-windows-x64-setup.exe".into(), browser_download_url: "u3".into(), size: 14 },
                ReleaseAsset { name: "Monzaire-Launcher-linux-x64.tar.gz".into(), browser_download_url: "u4".into(), size: 16 },
            ],
        };
        assert_eq!(find_launcher_asset_for(&rel, "macos-arm64", None).unwrap().name, "Monzaire-Launcher-macos-arm64.app.tar.gz");
        assert_eq!(find_launcher_asset_for(&rel, "windows-x64", None).unwrap().name, "Monzaire-Launcher-windows-x64-setup.exe");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn resolves_macos_app_bundle_from_inner_binary() {
        let exe = PathBuf::from("/Applications/Monzaire Launcher.app/Contents/MacOS/monzaire-launcher");
        assert_eq!(resolve_current_macos_app(&exe), PathBuf::from("/Applications/Monzaire Launcher.app"));
    }
}
