//! Monzaire Launcher: cross-platform installer, updater and game launcher for macOS, Windows and Linux.
//! Downloads the matching native release bundle (including bundled Node.js runtime and redistributable cars/tracks),
//! extracts it, writes a desktop/app shortcut and launches the simulator. Supports `--cli` for headless installs.

use eframe::egui;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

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
    busy: bool,
    error: Option<String>,
    latest: Option<Release>,
    installed: Option<InstalledMeta>,
}

impl Default for Status {
    fn default() -> Self {
        Self {
            phase: "Verificando última versão no GitHub...".into(),
            progress: 0.0,
            busy: false,
            error: None,
            latest: None,
            installed: None,
        }
    }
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
        s.progress = 0.0;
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
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Erro lendo stream: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Erro gravando disco: {e}"))?;
        hasher.update(&buf[..n]);
        done += n as u64;
        if let Ok(mut s) = status.lock() {
            s.progress = (done as f32 / total as f32).clamp(0.0, 0.85);
            s.phase = format!("Baixando... {:.1} / {:.1} MB", done as f64 / 1_048_576.0, total as f64 / 1_048_576.0);
        }
    }
    drop(file);

    if let Some(expected) = sums.get(&asset.name) {
        let actual = format!("{:x}", hasher.finalize());
        if &actual != expected {
            let _ = fs::remove_file(&archive_path);
            return Err(format!("Checksums SHA-256 não conferem para {}", asset.name));
        }
    }

    {
        let mut s = status.lock().unwrap();
        s.phase = "Extraindo arquivos...".into();
        s.progress = 0.88;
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

    // Flatten single nested folder if archive wrapped everything in `Monzaire-<platform>/`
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

    let _ = create_shortcut(install_dir);

    let mut s = status.lock().unwrap();
    s.installed = Some(meta);
    s.progress = 1.0;
    s.phase = format!("Monzaire {} instalado com sucesso!", release.tag_name);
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

fn create_shortcut(install_dir: &Path) -> Result<(), String> {
    let bin = game_binary(install_dir);
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_default();
        let cmd_path = PathBuf::from(home).join("Applications/Jogar Monzaire.command");
        let body = format!("#!/bin/sh\nexec \"{}\"\n", bin.display());
        fs::write(&cmd_path, body).map_err(|e| e.to_string())?;
        use std::os::unix::fs::PermissionsExt;
        let mut perm = fs::metadata(&cmd_path).map_err(|e| e.to_string())?.permissions();
        perm.set_mode(0o755);
        fs::set_permissions(&cmd_path, perm).map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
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
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let lnk = PathBuf::from(profile).join("Desktop").join("Monzaire.lnk");
            let ps = format!(
                "$s=(New-Object -COM WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.Save()",
                lnk.display().to_string().replace('\'', "''"),
                bin.display().to_string().replace('\'', "''"),
                install_dir.display().to_string().replace('\'', "''"),
            );
            let _ = Command::new("powershell").args(["-NoProfile", "-Command", &ps]).status();
        }
    }
    Ok(())
}

fn launch_game(install_dir: &Path) -> Result<(), String> {
    let bin = game_binary(install_dir);
    if !bin.exists() {
        return Err("Executável não encontrado. Instale o Monzaire primeiro.".into());
    }
    Command::new(bin)
        .current_dir(install_dir)
        .spawn()
        .map_err(|e| format!("Falha ao abrir o Monzaire: {e}"))?;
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

struct LauncherApp {
    install_dir: String,
    status: Arc<Mutex<Status>>,
}

impl LauncherApp {
    fn new() -> Self {
        let dir = default_install_dir();
        let installed = read_installed(&dir);
        let status = Arc::new(Mutex::new(Status { installed, ..Default::default() }));
        let st = status.clone();
        std::thread::spawn(move || {
            match fetch_latest() {
                Ok(rel) => {
                    let mut s = st.lock().unwrap();
                    s.phase = format!("Última versão disponível: {}", rel.tag_name);
                    s.latest = Some(rel);
                }
                Err(e) => {
                    let mut s = st.lock().unwrap();
                    s.error = Some(e);
                    s.phase = "Não foi possível consultar atualizações.".into();
                }
            }
        });
        Self { install_dir: dir.to_string_lossy().into_owned(), status }
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let bg = egui::Color32::from_rgb(8, 10, 15);
        let panel = egui::Color32::from_rgb(16, 20, 29);
        let volt = egui::Color32::from_rgb(204, 255, 0);
        let sub = egui::Color32::from_rgb(165, 176, 195);
        let red = egui::Color32::from_rgb(255, 70, 70);

        let st = self.status.lock().unwrap().clone();
        if st.busy || st.latest.is_none() && st.error.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = bg;
        visuals.override_text_color = Some(egui::Color32::from_rgb(246, 248, 252));
        ctx.set_visuals(visuals);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.colored_label(volt, egui::RichText::new("///").size(28.0).strong());
                ui.label(egui::RichText::new("MONZAIRE LAUNCHER").size(28.0).strong());
            });
            ui.colored_label(sub, format!("Plataforma detectada: {}  ·  Repositório: {REPO}", platform_tag()));
            ui.add_space(14.0);

            egui::Frame::NONE
                .fill(panel)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(204, 255, 0, 90)))
                .inner_margin(egui::Margin::same(16))
                .corner_radius(egui::CornerRadius::same(6))
                .show(ui, |ui| {
                    let installed_ver = st.installed.as_ref().map(|m| m.version.as_str()).unwrap_or("não instalado");
                    let latest_ver = st.latest.as_ref().map(|r| r.tag_name.as_str()).unwrap_or("...");
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Instalado:").color(sub));
                        ui.strong(installed_ver);
                        ui.add_space(20.0);
                        ui.label(egui::RichText::new("Última release:").color(sub));
                        ui.colored_label(volt, egui::RichText::new(latest_ver).strong());
                    });
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Pasta de instalação:").color(sub));
                    ui.add_enabled(!st.busy, egui::TextEdit::singleline(&mut self.install_dir).desired_width(f32::INFINITY));
                    ui.add_space(12.0);

                    if st.busy || st.progress > 0.0 {
                        ui.add(egui::ProgressBar::new(st.progress).fill(volt).text(&st.phase));
                    } else {
                        ui.colored_label(sub, &st.phase);
                    }
                    if let Some(err) = &st.error {
                        ui.add_space(6.0);
                        ui.colored_label(red, err);
                    }
                    if let Some(rel) = &st.latest {
                        if !rel.body.trim().is_empty() {
                            ui.add_space(8.0);
                            egui::ScrollArea::vertical().max_height(88.0).show(ui, |ui| {
                                ui.colored_label(sub, rel.body.trim());
                            });
                        }
                    }
                });

            ui.add_space(16.0);
            let dir_path = PathBuf::from(&self.install_dir);
            let has_bin = game_binary(&dir_path).exists();
            let needs_update = match (&st.installed, &st.latest) {
                (Some(inst), Some(lat)) => inst.version != lat.tag_name,
                (None, Some(_)) => true,
                _ => false,
            };

            ui.horizontal(|ui| {
                if has_bin && !st.busy {
                    let btn = egui::Button::new(egui::RichText::new("JOGAR AGORA").color(egui::Color32::BLACK).strong().size(15.0))
                        .fill(volt)
                        .min_size(egui::vec2(170.0, 42.0));
                    if ui.add(btn).clicked() {
                        if let Err(e) = launch_game(&dir_path) {
                            self.status.lock().unwrap().error = Some(e);
                        }
                    }
                }

                if let Some(rel) = st.latest.clone() {
                    let label = if has_bin {
                        if needs_update { format!("ATUALIZAR PARA {}", rel.tag_name) } else { "REINSTALAR".into() }
                    } else {
                        format!("INSTALAR {}", rel.tag_name)
                    };
                    let btn = egui::Button::new(egui::RichText::new(label).color(if has_bin { egui::Color32::WHITE } else { egui::Color32::BLACK }).strong().size(14.0))
                        .fill(if has_bin { panel } else { volt })
                        .min_size(egui::vec2(190.0, 42.0));
                    if ui.add_enabled(!st.busy, btn).clicked() {
                        let st_arc = self.status.clone();
                        let target = dir_path.clone();
                        {
                            let mut s = st_arc.lock().unwrap();
                            s.busy = true;
                            s.error = None;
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

                if ui.add(egui::Button::new("Pasta de mods").min_size(egui::vec2(120.0, 42.0))).clicked() {
                    open_folder(&user_mods_dir());
                }
            });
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
        viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 380.0]).with_resizable(false).with_title("Monzaire Launcher"),
        ..Default::default()
    };
    let _ = eframe::run_native("Monzaire Launcher", options, Box::new(|_cc| Ok(Box::new(LauncherApp::new()))));
}
