#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Monzaire Launcher: studio-grade cross-platform installer, updater and game launcher (macOS, Windows, Linux).
//! Inspired by the Brixell dark studio aesthetic: sidebar + topbar (`#14161B`), canvas (`#1C1F28`), rounded cards
//! (`#1A1D24`), Cobalt Blue (`#2F6BFF`) actions and Racing Volt (`#CCFF00`) status indicators.
//! Zero terminal/CMD windows on launch; creates native `Monzaire.app` on macOS, `.lnk` on Windows, `.desktop` on Linux.

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Margin, RichText, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Instant;

const REPO: &str = "gustavofvs/monzaire";
const API_LATEST: &str = "https://api.github.com/repos/gustavofvs/monzaire/releases/latest";

// ---- Brixell Dark Studio Palette ----
const SIDEBAR_BG: Color32 = Color32::from_rgb(20, 22, 27);      // #14161B
const CANVAS_BG: Color32 = Color32::from_rgb(28, 31, 40);       // #1C1F28
const CARD_BG: Color32 = Color32::from_rgb(26, 29, 36);         // #1A1D24
const CARD_HOVER: Color32 = Color32::from_rgb(33, 37, 47);      // #21252F
const BORDER: Color32 = Color32::from_rgb(43, 48, 61);          // #2B303D
const DIVIDER: Color32 = Color32::from_rgb(37, 41, 52);         // #252934
const COBALT: Color32 = Color32::from_rgb(47, 107, 255);        // #2F6BFF
const COBALT_SOFT: Color32 = Color32::from_rgba_premultiplied(12, 27, 64, 96);
const VOLT: Color32 = Color32::from_rgb(204, 255, 0);           // #CCFF00
const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
const ORANGE: Color32 = Color32::from_rgb(249, 115, 22);
const RED: Color32 = Color32::from_rgb(239, 68, 68);
const TEXT_PRI: Color32 = Color32::from_rgb(243, 245, 249);     // #F3F5F9
const TEXT_SEC: Color32 = Color32::from_rgb(154, 163, 181);     // #9AA3B5
const TEXT_MUTED: Color32 = Color32::from_rgb(102, 112, 133);   // #667085

const INTER_TTF: &[u8] = include_bytes!("../../game/assets/fonts/Inter.ttf");
const BARLOW_TTF: &[u8] = include_bytes!("../../game/assets/fonts/BarlowCondensed-Bold.ttf");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Home,
    Garage,
    Mods,
    Settings,
}

#[derive(Deserialize, Debug, Clone)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

#[derive(Deserialize, Debug, Clone)]
struct Release {
    tag_name: String,
    #[allow(dead_code)]
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
struct InstalledMeta {
    version: String,
    platform: String,
}

#[derive(Clone, Debug)]
struct Status {
    phase: String,
    progress: f32,
    speed_mbs: f32,
    busy: bool,
    checking: bool,
    error: Option<String>,
    notice: Option<String>,
    latest: Option<Release>,
    installed: Option<InstalledMeta>,
}

impl Default for Status {
    fn default() -> Self {
        Self {
            phase: "Consultando última versão...".into(),
            progress: 0.0,
            speed_mbs: 0.0,
            busy: false,
            checking: true,
            error: None,
            notice: None,
            latest: None,
            installed: None,
        }
    }
}

struct CarCard {
    slot: &'static str,
    color: Color32,
    id: &'static str,
    name: &'static str,
    class: &'static str,
    power: &'static str,
    weight: &'static str,
    vmax: &'static str,
    desc: &'static str,
}

const GARAGE_CARS: [CarCard; 4] = [
    CarCard {
        slot: "1",
        color: Color32::from_rgb(16, 185, 129),
        id: "m3-g80",
        name: "M3 Competition (G80)",
        class: "Sedã Esportivo · 3D GLB",
        power: "510 cv",
        weight: "1805 kg",
        vmax: "300 km/h",
        desc: "Motor S58 3.0L biturbo I6 com estralos reais (pops, bangs, crackles e upshift crack) e 4 ponteiras com labaredas.",
    },
    CarCard {
        slot: "2",
        color: Color32::from_rgb(59, 130, 246),
        id: "lc26",
        name: "F1 2026 (LC26)",
        class: "Fórmula 1 · CC BY 4.0",
        power: "750 kW",
        weight: "768 kg",
        vmax: "345 km/h",
        desc: "Modelo 3D original de alta fidelidade por Nimaxo com aerodinâmica ativa (modo reta) e híbrido ERS.",
    },
    CarCard {
        slot: "3",
        color: Color32::from_rgb(239, 68, 68),
        id: "lmh-499",
        name: "Hypercar 499",
        class: "Le Mans Hypercar · 3D GLB",
        power: "500 kW",
        weight: "1110 kg",
        vmax: "340 km/h",
        desc: "Protótipo fechado de endurance esculpido com tração híbrida AWD acima de 190 km/h e barbatana dorsal.",
    },
    CarCard {
        slot: "4",
        color: Color32::from_rgb(249, 115, 22),
        id: "sr3-xxr",
        name: "SR3 XXR",
        class: "Protótipo de Clube · 3D GLB",
        power: "232 cv",
        weight: "742 kg",
        vmax: "245 km/h",
        desc: "Cockpit aberto leve com asa traseira swan-neck, motor aspirado 10.500 rpm e resposta cirúrgica em curva.",
    },
];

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

fn list_local_entries(sub: &str, marker: &str) -> Vec<String> {
    let mut out = Vec::new();
    let dir = user_mods_dir().join(sub);
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.path().join(marker).exists() {
                out.push(e.file_name().to_string_lossy().into_owned());
            }
        }
    }
    out.sort();
    out
}

fn find_asset(release: &Release) -> Option<ReleaseAsset> {
    let tag = platform_tag();
    let expected = format!("Monzaire-{tag}");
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

fn download_and_install(release: &Release, install_dir: &Path, status: &Arc<Mutex<Status>>) -> Result<(), String> {
    let asset = find_asset(release).ok_or_else(|| format!("Nenhum pacote encontrado para {} na release {}", platform_tag(), release.tag_name))?;
    let sums = fetch_sha256_map(release);

    {
        let mut s = status.lock().unwrap();
        s.phase = format!("Baixando {} ({:.1} MB)...", asset.name, asset.size as f64 / 1_048_576.0);
        s.progress = 0.02;
        s.speed_mbs = 0.0;
    }

    let tmp_dir = std::env::temp_dir().join("monzaire-launcher");
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Erro ao criar pasta temporária: {e}"))?;
    let archive_path = tmp_dir.join(&asset.name);

    let mut resp = ureq::get(&asset.browser_download_url)
        .header("User-Agent", "monzaire-launcher")
        .call()
        .map_err(|e| format!("Falha no download: {e}"))?;
    let total = asset.size.max(1);
    let mut reader = resp.body_mut().as_reader();
    let mut file = File::create(&archive_path).map_err(|e| format!("Erro ao gravar arquivo: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    let t0 = Instant::now();
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Erro lendo stream: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Erro gravando disco: {e}"))?;
        hasher.update(&buf[..n]);
        done += n as u64;
        let elapsed = t0.elapsed().as_secs_f32().max(0.05);
        if let Ok(mut s) = status.lock() {
            s.progress = (done as f32 / total as f32).clamp(0.0, 0.85);
            s.speed_mbs = (done as f32 / 1_048_576.0) / elapsed;
            s.phase = format!("Baixando {:.1} / {:.1} MB  ({:.1} MB/s)", done as f64 / 1_048_576.0, total as f64 / 1_048_576.0, s.speed_mbs);
        }
    }
    drop(file);

    if let Some(expected) = sums.get(&asset.name) {
        {
            let mut s = status.lock().unwrap();
            s.phase = "Verificando integridade SHA-256...".into();
            s.progress = 0.87;
        }
        let actual = format!("{:x}", hasher.finalize());
        if &actual != expected {
            let _ = fs::remove_file(&archive_path);
            return Err(format!("Checksums SHA-256 não conferem para {}", asset.name));
        }
    }

    {
        let mut s = status.lock().unwrap();
        s.phase = "Extraindo pacote e preparando atalho...".into();
        s.progress = 0.92;
    }

    if install_dir.exists() {
        let _ = fs::remove_dir_all(install_dir);
    }
    fs::create_dir_all(install_dir).map_err(|e| format!("Erro criando pasta de instalação: {e}"))?;

    if asset.name.ends_with(".tar.gz") {
        let f = File::open(&archive_path).map_err(|e| format!("Erro abrindo pacote: {e}"))?;
        let gz = flate2::read::GzDecoder::new(f);
        let mut ar = tar::Archive::new(gz);
        ar.unpack(install_dir).map_err(|e| format!("Erro extraindo .tar.gz: {e}"))?;
    } else if asset.name.ends_with(".zip") {
        let f = File::open(&archive_path).map_err(|e| format!("Erro abrindo zip: {e}"))?;
        let mut za = zip::ZipArchive::new(f).map_err(|e| format!("Erro lendo zip: {e}"))?;
        for i in 0..za.len() {
            let mut entry = za.by_index(i).map_err(|e| format!("Erro zip entry: {e}"))?;
            let Some(enclosed) = entry.enclosed_name().map(PathBuf::from) else { continue };
            let out_path = install_dir.join(enclosed);
            if entry.is_dir() {
                fs::create_dir_all(&out_path).map_err(|e| format!("Erro mkdir: {e}"))?;
            } else {
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent).map_err(|e| format!("Erro mkdir parent: {e}"))?;
                }
                let mut out = File::create(&out_path).map_err(|e| format!("Erro create: {e}"))?;
                std::io::copy(&mut entry, &mut out).map_err(|e| format!("Erro copy: {e}"))?;
            }
        }
    }
    let _ = fs::remove_file(&archive_path);
    flatten_single_subdir(install_dir)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for rel in ["monzaire", "runtime/node"] {
            let p = install_dir.join(rel);
            if p.exists() {
                let mut perm = fs::metadata(&p).map_err(|e| e.to_string())?.permissions();
                perm.set_mode(0o755);
                fs::set_permissions(&p, perm).map_err(|e| e.to_string())?;
            }
        }
    }

    let meta = InstalledMeta { version: release.tag_name.clone(), platform: platform_tag().into() };
    fs::write(install_dir.join("version.json"), serde_json::to_string_pretty(&meta).unwrap_or_default())
        .map_err(|e| format!("Erro salvando version.json: {e}"))?;

    let _ = create_shortcut(install_dir, &release.tag_name);

    let mut s = status.lock().unwrap();
    s.installed = Some(meta);
    s.progress = 1.0;
    s.speed_mbs = 0.0;
    s.phase = format!("Monzaire {} instalado e pronto!", release.tag_name);
    s.notice = Some("Atalho nativo criado sem abrir terminal/CMD.".into());
    Ok(())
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
                let to = dir.join(item.file_name());
                fs::rename(item.path(), to).map_err(|e| e.to_string())?;
            }
            let _ = fs::remove_dir_all(&nested);
        }
    }
    Ok(())
}

/// Create a native OS shortcut that never flashes a CMD or Terminal.app window.
fn create_shortcut(install_dir: &Path, tag: &str) -> Result<(), String> {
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
            let _ = Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps]).creation_flags(0x0800_0000).status();
        }
    }
    Ok(())
}

fn launch_game(install_dir: &Path, direct_highway: bool) -> Result<(), String> {
    let bin = game_binary(install_dir);
    if !bin.exists() {
        return Err("Executável não encontrado. Clique em Instalar primeiro.".into());
    }
    let mut cmd = Command::new(bin);
    cmd.current_dir(install_dir);
    if direct_highway {
        cmd.env("MONZAIRE_CAR", "m3-g80").env("MONZAIRE_TRACK", "rodovia-anel").env("MONZAIRE_COSTURA", "1");
    }
    cmd.spawn().map_err(|e| format!("Falha ao abrir o Monzaire: {e}"))?;
    Ok(())
}

fn open_folder(dir: &Path) {
    let _ = fs::create_dir_all(dir);
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(dir).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("explorer").arg(dir).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = Command::new("xdg-open").arg(dir).spawn();
}

fn setup_fonts_and_style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("inter".into(), FontData::from_static(INTER_TTF).into());
    fonts.font_data.insert("barlow".into(), FontData::from_static(BARLOW_TTF).into());
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "inter".into());
    fonts.families.insert(FontFamily::Name("display".into()), vec!["barlow".into(), "inter".into()]);
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    let mut v = egui::Visuals::dark();
    v.panel_fill = CANVAS_BG;
    v.window_fill = CARD_BG;
    v.extreme_bg_color = SIDEBAR_BG;
    v.faint_bg_color = CARD_HOVER;
    v.override_text_color = Some(TEXT_PRI);
    v.widgets.noninteractive.bg_fill = CARD_BG;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.bg_fill = Color32::from_rgb(32, 36, 46);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.corner_radius = CornerRadius::same(7);
    v.widgets.hovered.bg_fill = Color32::from_rgb(42, 47, 60);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, COBALT);
    v.widgets.hovered.corner_radius = CornerRadius::same(7);
    v.widgets.active.bg_fill = COBALT;
    v.widgets.active.corner_radius = CornerRadius::same(7);
    style.visuals = v;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    ctx.set_style(style);
}

struct LauncherApp {
    tab: Tab,
    install_dir: String,
    direct_highway: bool,
    status: Arc<Mutex<Status>>,
}

impl LauncherApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts_and_style(&cc.egui_ctx);
        let dir = default_install_dir();
        let installed = read_installed(&dir);
        let status = Arc::new(Mutex::new(Status { installed, ..Default::default() }));
        let app = Self { tab: Tab::Home, install_dir: dir.to_string_lossy().into_owned(), direct_highway: false, status };
        app.check_updates();
        app
    }

    fn check_updates(&self) {
        let st = self.status.clone();
        if let Ok(mut s) = st.lock() {
            s.checking = true;
            s.error = None;
        }
        std::thread::spawn(move || match fetch_latest() {
            Ok(rel) => {
                let mut s = st.lock().unwrap();
                s.checking = false;
                s.phase = format!("Release {} pronta para jogar", rel.tag_name);
                s.latest = Some(rel);
            }
            Err(e) => {
                let mut s = st.lock().unwrap();
                s.checking = false;
                s.error = Some(e);
                s.phase = "Sem conexão com o GitHub.".into();
            }
        });
    }

    fn start_install(&self, rel: Release) {
        let st_arc = self.status.clone();
        let target = PathBuf::from(&self.install_dir);
        {
            let mut s = st_arc.lock().unwrap();
            s.busy = true;
            s.error = None;
            s.notice = None;
            s.progress = 0.01;
        }
        std::thread::spawn(move || {
            let res = download_and_install(&rel, &target, &st_arc);
            let mut s = st_arc.lock().unwrap();
            s.busy = false;
            if let Err(e) = res {
                s.error = Some(e);
                s.phase = "Instalação interrompida.".into();
            }
        });
    }
}

fn studio_card() -> egui::Frame {
    egui::Frame::NONE
        .fill(CARD_BG)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(16))
}

fn pill(ui: &mut egui::Ui, label: &str, fg: Color32, bg: Color32, border: Color32) {
    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(11.5).strong().color(fg));
        });
}

fn display_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name("display".into()))
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let st = self.status.lock().unwrap().clone();
        if st.busy || st.checking {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }

        let dir_path = PathBuf::from(&self.install_dir);
        let has_bin = game_binary(&dir_path).exists();
        let needs_update = match (&st.installed, &st.latest) {
            (Some(i), Some(l)) => i.version != l.tag_name,
            (None, Some(_)) => true,
            _ => false,
        };

        // ---- Top Bar (Brixell-style 54px studio header) ----
        egui::TopBottomPanel::top("header")
            .exact_height(54.0)
            .frame(egui::Frame::NONE.fill(SIDEBAR_BG).stroke(Stroke::new(1.0_f32, DIVIDER)).inner_margin(Margin::symmetric(18, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("///").font(display_font(22.0)).color(COBALT));
                    ui.label(RichText::new("MONZAIRE").font(display_font(22.0)).color(TEXT_PRI));
                    ui.add_space(24.0);

                    for (tab, label) in [(Tab::Home, "Início"), (Tab::Garage, "Garagem"), (Tab::Mods, "Mods"), (Tab::Settings, "Ajustes")] {
                        let active = self.tab == tab;
                        let text = RichText::new(label).size(13.5).strong().color(if active { TEXT_PRI } else { TEXT_SEC });
                        let btn = egui::Button::new(text)
                            .fill(if active { COBALT_SOFT } else { Color32::TRANSPARENT })
                            .stroke(if active { Stroke::new(1.0_f32, COBALT) } else { Stroke::NONE })
                            .corner_radius(CornerRadius::same(7))
                            .min_size(Vec2::new(76.0, 32.0));
                        if ui.add(btn).clicked() {
                            self.tab = tab;
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (status_txt, fg, bg, bd) = if st.busy {
                            ("Instalando...", COBALT, COBALT_SOFT, COBALT)
                        } else if has_bin && !needs_update {
                            ("● Pronto", VOLT, Color32::from_rgba_unmultiplied(40, 52, 8, 90), Color32::from_rgba_unmultiplied(204, 255, 0, 120))
                        } else if has_bin && needs_update {
                            ("↑ Atualização", COBALT, COBALT_SOFT, COBALT)
                        } else {
                            ("Não instalado", ORANGE, Color32::from_rgba_unmultiplied(70, 32, 8, 90), ORANGE)
                        };
                        pill(ui, status_txt, fg, bg, bd);
                        pill(ui, platform_label(), TEXT_SEC, CARD_BG, BORDER);
                    });
                });
            });

        // ---- Left Studio Sidebar (258px, Brixell filament-slot vibe) ----
        egui::SidePanel::left("sidebar")
            .exact_width(258.0)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(SIDEBAR_BG).stroke(Stroke::new(1.0_f32, DIVIDER)).inner_margin(Margin::same(16)))
            .show(ctx, |ui| {
                ui.label(RichText::new("INSTALAÇÃO").size(11.0).strong().color(TEXT_MUTED));
                ui.add_space(4.0);
                studio_card().inner_margin(Margin::same(12)).show(ui, |ui| {
                    let inst = st.installed.as_ref().map(|m| m.version.as_str()).unwrap_or("—");
                    let lat = st.latest.as_ref().map(|r| r.tag_name.as_str()).unwrap_or("...");
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Local").size(12.5).color(TEXT_SEC));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(inst).size(12.5).strong().color(TEXT_PRI));
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("GitHub").size(12.5).color(TEXT_SEC));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(lat).size(12.5).strong().color(VOLT));
                        });
                    });
                    ui.add_space(4.0);
                    if ui.add_enabled(!st.checking && !st.busy, egui::Button::new(RichText::new("Verificar atualizações").size(12.0)).min_size(Vec2::new(ui.available_width(), 28.0))).clicked() {
                        self.check_updates();
                    }
                });

                ui.add_space(16.0);
                ui.label(RichText::new("CARROS 3D INCLUSOS").size(11.0).strong().color(TEXT_MUTED));
                ui.add_space(4.0);
                for car in &GARAGE_CARS {
                    egui::Frame::NONE
                        .fill(CARD_BG)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                egui::Frame::NONE
                                    .fill(car.color)
                                    .corner_radius(CornerRadius::same(5))
                                    .inner_margin(Margin::symmetric(8, 3))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(car.slot).size(11.5).strong().color(Color32::WHITE));
                                    });
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(RichText::new(car.name).size(12.5).strong().color(TEXT_PRI));
                                    ui.label(RichText::new(car.power).size(11.0).color(TEXT_MUTED));
                                });
                            });
                        });
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if ui.add(egui::Button::new(RichText::new("Recriar atalho nativo").size(12.0)).min_size(Vec2::new(ui.available_width(), 30.0))).clicked() {
                        let ver = st.installed.as_ref().map(|m| m.version.as_str()).unwrap_or("v0.1.1");
                        let _ = create_shortcut(&dir_path, ver);
                        if let Ok(mut s) = self.status.lock() {
                            s.notice = Some("Atalho nativo recriado!".into());
                        }
                    }
                    if ui.add(egui::Button::new(RichText::new("Abrir pasta de mods").size(12.0)).min_size(Vec2::new(ui.available_width(), 30.0))).clicked() {
                        open_folder(&user_mods_dir());
                    }
                });
            });

        // ---- Main Studio Canvas (#1C1F28) ----
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(CANVAS_BG).inner_margin(Margin::same(22)))
            .show(ctx, |ui| {
                match self.tab {
                    Tab::Home => {
                        // Hero Card
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(22, 26, 36))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(47, 107, 255, 110)))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::same(22))
                            .show(ui, |ui| {
                                ui.label(RichText::new("SIMULADOR DE CORRIDA · 500 HZ").size(11.5).strong().color(COBALT));
                                ui.add_space(2.0);
                                ui.label(RichText::new("MONZAIRE STUDIO").font(display_font(42.0)).color(TEXT_PRI));
                                ui.label(RichText::new("BMW M3 G80 com estralos reais S58, F1 2026 CC BY 4.0, Hypercar 499, SR3 XXR e Rodovia de 7 faixas.").size(13.5).color(TEXT_SEC));
                                ui.add_space(12.0);
                                ui.horizontal_wrapped(|ui| {
                                    for tag in ["3D .glb Esculpido", "Som S58 + Estralos", "Rodovia 14,3 km", "Node.js Embutido", "Sem CMD"] {
                                        pill(ui, tag, TEXT_PRI, CARD_BG, BORDER);
                                    }
                                });
                                ui.add_space(18.0);
                                ui.horizontal(|ui| {
                                    if has_bin && !st.busy {
                                        let play = egui::Button::new(RichText::new("▶   JOGAR AGORA").size(14.5).strong().color(Color32::WHITE))
                                            .fill(COBALT)
                                            .stroke(Stroke::NONE)
                                            .corner_radius(CornerRadius::same(8))
                                            .min_size(Vec2::new(190.0, 44.0));
                                        if ui.add(play).clicked() {
                                            if let Err(e) = launch_game(&dir_path, self.direct_highway) {
                                                self.status.lock().unwrap().error = Some(e);
                                            }
                                        }
                                    }
                                    if let Some(rel) = st.latest.clone() {
                                        let label = if !has_bin {
                                            format!("⬇   INSTALAR {}", rel.tag_name)
                                        } else if needs_update {
                                            format!("↑   ATUALIZAR PARA {}", rel.tag_name)
                                        } else {
                                            "Reinstalar".into()
                                        };
                                        let primary = !has_bin || needs_update;
                                        let btn = egui::Button::new(RichText::new(label).size(13.5).strong().color(TEXT_PRI))
                                            .fill(if primary { COBALT } else { CARD_HOVER })
                                            .stroke(Stroke::new(1.0_f32, if primary { COBALT } else { BORDER }))
                                            .corner_radius(CornerRadius::same(8))
                                            .min_size(Vec2::new(if primary { 200.0 } else { 116.0 }, 44.0));
                                        if ui.add_enabled(!st.busy, btn).clicked() {
                                            self.start_install(rel);
                                        }
                                    }
                                });
                            });

                        ui.add_space(14.0);

                        // Status / Progress Card
                        studio_card().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("STATUS").size(11.0).strong().color(TEXT_MUTED));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(format!("{:.0}%", st.progress * 100.0)).size(12.0).strong().color(if st.progress >= 1.0 { VOLT } else { TEXT_SEC }));
                                });
                            });
                            ui.add_space(4.0);
                            ui.add(egui::ProgressBar::new(st.progress).fill(if st.progress >= 1.0 { GREEN } else { COBALT }).desired_height(10.0).corner_radius(CornerRadius::same(6)));
                            ui.add_space(4.0);
                            ui.label(RichText::new(&st.phase).size(12.5).color(TEXT_SEC));
                            if let Some(n) = &st.notice {
                                ui.label(RichText::new(n).size(12.0).color(VOLT));
                            }
                            if let Some(e) = &st.error {
                                ui.label(RichText::new(e).size(12.0).color(RED));
                            }
                        });

                        // Release Notes
                        if let Some(rel) = &st.latest {
                            if !rel.body.trim().is_empty() {
                                ui.add_space(14.0);
                                studio_card().show(ui, |ui| {
                                    ui.label(RichText::new(format!("NOTAS DA VERSÃO {}", rel.tag_name)).size(11.0).strong().color(TEXT_MUTED));
                                    ui.add_space(6.0);
                                    egui::ScrollArea::vertical().max_height(130.0).show(ui, |ui| {
                                        ui.label(RichText::new(rel.body.trim()).size(12.5).color(TEXT_SEC));
                                    });
                                });
                            }
                        }
                    }

                    Tab::Garage => {
                        ui.label(RichText::new("Garagem 3D").font(display_font(30.0)).color(TEXT_PRI));
                        ui.label(RichText::new("Todos os carros vêm com modelo 3D .glb e banco de áudio próprio prontos no pacote.").size(13.0).color(TEXT_SEC));
                        ui.add_space(12.0);
                        egui::Grid::new("garage_grid").spacing(Vec2::new(14.0, 14.0)).num_columns(2).show(ui, |ui| {
                            for (idx, car) in GARAGE_CARS.iter().enumerate() {
                                ui.allocate_ui(Vec2::new(292.0, 168.0), |ui| {
                                    studio_card().show(ui, |ui| {
                                        ui.set_min_size(Vec2::new(260.0, 134.0));
                                        ui.horizontal(|ui| {
                                            egui::Frame::NONE.fill(car.color).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(8, 3)).show(ui, |ui| {
                                                ui.label(RichText::new(car.slot).strong().color(Color32::WHITE));
                                            });
                                            ui.label(RichText::new(car.name).size(16.0).strong().color(TEXT_PRI));
                                        });
                                        ui.label(RichText::new(car.class).size(11.5).color(COBALT));
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(car.desc).size(12.0).color(TEXT_SEC));
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            pill(ui, car.power, TEXT_PRI, SIDEBAR_BG, BORDER);
                                            pill(ui, car.weight, TEXT_PRI, SIDEBAR_BG, BORDER);
                                            pill(ui, car.vmax, VOLT, SIDEBAR_BG, BORDER);
                                        });
                                        let _ = car.id;
                                    });
                                });
                                if idx % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                    }

                    Tab::Mods => {
                        ui.label(RichText::new("Mods Locais").font(display_font(30.0)).color(TEXT_PRI));
                        ui.label(RichText::new("Carros e pistas colocados na sua pasta de dados têm prioridade automática sobre os embutidos.").size(13.0).color(TEXT_SEC));
                        ui.add_space(12.0);
                        let local_cars = list_local_entries("cars", "car.json");
                        let local_tracks = list_local_entries("tracks", "track_data.json");
                        studio_card().show(ui, |ui| {
                            ui.label(RichText::new(format!("CARROS DETECTADOS ({})", local_cars.len())).size(11.0).strong().color(TEXT_MUTED));
                            if local_cars.is_empty() {
                                ui.label(RichText::new("Nenhum mod extra — usando os 4 carros 3D embutidos.").size(12.5).color(TEXT_SEC));
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    for c in &local_cars {
                                        pill(ui, c, VOLT, SIDEBAR_BG, BORDER);
                                    }
                                });
                            }
                            ui.add_space(10.0);
                            ui.label(RichText::new(format!("PISTAS DETECTADAS ({})", local_tracks.len())).size(11.0).strong().color(TEXT_MUTED));
                            if local_tracks.is_empty() {
                                ui.label(RichText::new("Nenhuma pista extra — usando Anel Expresso e RISE Motordrome.").size(12.5).color(TEXT_SEC));
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    for t in &local_tracks {
                                        pill(ui, t, COBALT, SIDEBAR_BG, BORDER);
                                    }
                                });
                            }
                            ui.add_space(12.0);
                            if ui.add(egui::Button::new("Abrir pasta de mods no sistema").fill(COBALT).corner_radius(CornerRadius::same(7)).min_size(Vec2::new(220.0, 34.0))).clicked() {
                                open_folder(&user_mods_dir());
                            }
                        });
                    }

                    Tab::Settings => {
                        ui.label(RichText::new("Ajustes").font(display_font(30.0)).color(TEXT_PRI));
                        ui.add_space(10.0);
                        studio_card().show(ui, |ui| {
                            ui.label(RichText::new("PASTA DE INSTALAÇÃO").size(11.0).strong().color(TEXT_MUTED));
                            ui.add_enabled(!st.busy, egui::TextEdit::singleline(&mut self.install_dir).desired_width(f32::INFINITY));
                            ui.add_space(6.0);
                            if ui.button("Restaurar pasta padrão").clicked() {
                                self.install_dir = default_install_dir().to_string_lossy().into_owned();
                            }
                            ui.add_space(14.0);
                            ui.label(RichText::new("INICIALIZAÇÃO").size(11.0).strong().color(TEXT_MUTED));
                            ui.checkbox(&mut self.direct_highway, "Abrir direto na Rodovia (Costura) com BMW M3 G80");
                        });
                    }
                }
            });
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--cli") {
        let dir = default_install_dir();
        println!("Monzaire Launcher CLI — {REPO} ({})", platform_tag());
        let rel = match fetch_latest() {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        };
        let status = Arc::new(Mutex::new(Status::default()));
        if let Err(e) = download_and_install(&rel, &dir, &status) {
            eprintln!("Erro: {e}");
            std::process::exit(1);
        }
        println!("Instalado {} em {}", rel.tag_name, dir.display());
        return;
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 600.0])
            .with_min_inner_size([840.0, 540.0])
            .with_title("Monzaire Launcher"),
        ..Default::default()
    };
    let _ = eframe::run_native("Monzaire Launcher", options, Box::new(|cc| Ok(Box::new(LauncherApp::new(cc)))));
}
