//! LibreCorsa's own HUD layouts, run as they are: a transparent WebKit view over the game's window shows LibreCorsa's
//! HUD page (its `hud-live` page, built by `tools/build_hud.sh` into the user data folder and served here on
//! localhost), and every frame hands it the CarTelemetry the physics process (LibreCorsa's sim) produced.
//! "Estilo do painel" picks it ("LibreCorsa F1"). macOS only.
use crate::menu::{AppState, Paused, Settings};
use crate::Drive;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, RawHandleWrapper};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use objc2_foundation::{NSNumber, NSRect, NSString, NSURL, NSURLRequest};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;

#[link(name = "WebKit", kind = "framework")]
unsafe extern "C" {}

pub fn on(s: &Settings) -> bool {
    s.hud && s.hud_style == "f1" && page_ready()
}

/// The HUD page is in the user data folder
pub fn page_ready() -> bool {
    static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *READY.get_or_init(|| hud_dir().join("index.html").exists())
}

fn hud_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join("Library/Application Support/Monzaire/hud")
}

/// Serves the HUD page's folder on a free localhost port, for the web view only
fn serve() -> Option<u16> {
    let dir = hud_dir();
    if !dir.join("index.html").exists() {
        eprintln!("Monzaire: no HUD page in {} (run tools/build_hud.sh)", dir.display());
        return None;
    }
    let listener = TcpListener::bind("127.0.0.1:0").ok()?;
    let port = listener.local_addr().ok()?.port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let dir = dir.clone();
            std::thread::spawn(move || {
                let mut stream = stream;
                let mut reader = BufReader::new(match stream.try_clone() {
                    Ok(s) => s,
                    Err(_) => return,
                });
                let mut first = String::new();
                if reader.read_line(&mut first).is_err() {
                    return;
                }
                // Skip the headers
                let mut h = String::new();
                while reader.read_line(&mut h).is_ok_and(|n| n > 2) {
                    h.clear();
                }
                let path = first.split_whitespace().nth(1).unwrap_or("/").split(['?', '#']).next().unwrap_or("/").to_string();
                let rel = if path == "/" || path.starts_with("/hud-live") { "index.html".to_string() } else { path.trim_start_matches('/').to_string() };
                let file = dir.join(&rel);
                let ok = !rel.contains("..") && file.starts_with(&dir);
                let (status, body) = match ok.then(|| std::fs::read(&file).ok()).flatten() {
                    Some(b) => ("200 OK", b),
                    None => ("404 Not Found", Vec::new()),
                };
                let kind = match file.extension().and_then(|e| e.to_str()).unwrap_or("") {
                    "html" => "text/html; charset=utf-8",
                    "js" => "text/javascript",
                    "css" => "text/css",
                    "woff2" => "font/woff2",
                    "svg" => "image/svg+xml",
                    "png" => "image/png",
                    "json" | "txt" => "application/json",
                    _ => "application/octet-stream",
                };
                let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: max-age=3600\r\nConnection: close\r\n\r\n", body.len());
                let _ = stream.write_all(&body);
            });
        }
    });
    Some(port)
}

/// The web view and where its page is
#[derive(Default)]
pub struct WebHud {
    view: Option<Retained<AnyObject>>,
    window: Option<Retained<AnyObject>>,
    parent: Option<Retained<AnyObject>>,
    rect: (f64, f64, f64, f64),
    port: Option<u16>,
    tried: bool,
    shown: bool,
    frames: u32,
    map: String,
    scale: f32,
}

pub struct WebHudPlugin;

impl Plugin for WebHudPlugin {
    fn build(&self, app: &mut App) {
        app.insert_non_send(WebHud::default()).add_systems(Update, (update, feed).chain().after(crate::step_physics));
    }
}

/// The parent window's content area, in screen points
unsafe fn content_rect(parent: &AnyObject) -> NSRect {
    unsafe {
        let frame: NSRect = msg_send![parent, frame];
        msg_send![parent, contentRectForFrameRect: frame]
    }
}

/// A clear, click-through window over the game's window, moving with it, holding the web view: in a window of its own
/// the page doesn't make the system recomposite the game's Metal picture with it every frame
unsafe fn make_view(ns_view: *mut AnyObject, url: &str) -> Option<(Retained<AnyObject>, Retained<AnyObject>)> {
    unsafe {
        let parent: *mut AnyObject = msg_send![ns_view, window];
        let parent = parent.as_ref()?;
        let rect = content_rect(parent);
        let alloc: *mut AnyObject = msg_send![class!(NSWindow), alloc];
        // Borderless, buffered
        let raw: *mut AnyObject = msg_send![alloc, initWithContentRect: rect, styleMask: 0usize, backing: 2usize, defer: false];
        let window = Retained::from_raw(raw)?;
        let _: () = msg_send![&*window, setReleasedWhenClosed: false];
        let _: () = msg_send![&*window, setOpaque: false];
        let clear: *mut AnyObject = msg_send![class!(NSColor), clearColor];
        let _: () = msg_send![&*window, setBackgroundColor: clear];
        let _: () = msg_send![&*window, setHasShadow: false];
        let _: () = msg_send![&*window, setIgnoresMouseEvents: true];

        let content: *mut AnyObject = msg_send![&*window, contentView];
        let bounds: NSRect = msg_send![content, bounds];
        let config: Retained<AnyObject> = msg_send![class!(WKWebViewConfiguration), new];
        let alloc: *mut AnyObject = msg_send![class!(WKWebView), alloc];
        let raw: *mut AnyObject = msg_send![alloc, initWithFrame: bounds, configuration: &*config];
        let view = Retained::from_raw(raw)?;
        // Clear: only the HUD's own glass draws over the game
        let no = NSNumber::new_bool(false);
        let _: () = msg_send![&*view, setValue: &*no, forKey: &*NSString::from_str("drawsBackground")];
        // Width and height follow the window
        let _: () = msg_send![&*view, setAutoresizingMask: 18usize];
        let _: () = msg_send![content, addSubview: &*view];
        let url = NSURL::URLWithString(&NSString::from_str(url))?;
        let req = NSURLRequest::requestWithURL(&url);
        let _: *mut AnyObject = msg_send![&*view, loadRequest: &*req];
        // Above the game's window, moving with it
        let _: () = msg_send![parent, addChildWindow: &*window, ordered: 1isize];
        Some((window, view))
    }
}

fn eval(view: &AnyObject, js: &str) {
    let s = NSString::from_str(js);
    let none: Option<&block2::Block<dyn Fn(*mut AnyObject, *mut AnyObject)>> = None;
    unsafe {
        let _: () = msg_send![view, evaluateJavaScript: &*s, completionHandler: none];
    }
}

#[allow(clippy::too_many_arguments)]
fn update(
    mut hud: NonSendMut<WebHud>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    paused: Res<Paused>,
    loading: Res<crate::loading::Loading>,
    mut drive: Option<ResMut<Drive>>,
    window: Query<&RawHandleWrapper, With<PrimaryWindow>>,
) {
    let want = on(&settings) && *state.get() == AppState::Driving && !paused.0 && !loading.on && drive.is_some();

    if want && hud.view.is_none() && !hud.tried {
        hud.tried = true;
        hud.port = serve();
        if let (Some(port), Ok(w)) = (hud.port, window.single()) {
            if let raw_window_handle::RawWindowHandle::AppKit(h) = w.get_window_handle() {
                let url = format!("http://127.0.0.1:{port}/hud-live");
                match unsafe { make_view(h.ns_view.as_ptr() as *mut AnyObject, &url) } {
                    Some((w, v)) => {
                        hud.parent = unsafe {
                            let p: *mut AnyObject = msg_send![&*w, parentWindow];
                            Retained::retain(p)
                        };
                        hud.window = Some(w);
                        hud.view = Some(v);
                    }
                    None => eprintln!("Monzaire: the HUD web view did not open"),
                }
            }
        }
    }
    let (Some(view), Some(window)) = (hud.view.clone(), hud.window.clone()) else { return };
    if want != hud.shown {
        hud.shown = want;
        unsafe {
            if want {
                if let Some(p) = hud.parent.as_ref() {
                    let _: () = msg_send![&**p, addChildWindow: &*window, ordered: 1isize];
                }
            } else {
                if let Some(p) = hud.parent.as_ref() {
                    let _: () = msg_send![&**p, removeChildWindow: &*window];
                }
                let _: () = msg_send![&*window, orderOut: std::ptr::null::<AnyObject>()];
            }
        }
    }
    // Over the game's window as it is resized or goes full screen
    if want {
        if let Some(p) = hud.parent.as_ref() {
            let r = unsafe { content_rect(p) };
            let key = (r.origin.x, r.origin.y, r.size.width, r.size.height);
            if key != hud.rect {
                hud.rect = key;
                unsafe {
                    let _: () = msg_send![&*window, setFrame: r, display: true];
                }
            }
        }
    }
    if !want {
        return;
    }
    let Some(mut drive) = drive else { return };
    hud.frames += 1;
    // The circuit for its map: again now and then until the page has surely taken it
    if hud.map.is_empty() {
        hud.map = drive.sim.hud_map();
        return;
    }
    if hud.frames < 600 && hud.frames % 30 == 1 {
        eval(&view, &format!("window.__lcMap&&window.__lcMap({})", hud.map));
    }
    if (settings.hud_scale - hud.scale).abs() > 1e-3 || hud.frames % 120 == 2 {
        hud.scale = settings.hud_scale;
        eval(&view, &format!("window.__lcScale&&window.__lcScale({})", settings.hud_scale));
    }
}

/// Hands the page this frame's telemetry (after the physics step brought it)
pub fn feed(hud: NonSend<WebHud>, mut drive: Option<ResMut<Drive>>, time: Res<Time<Real>>, mut next: Local<f32>) {
    // The telemetry is asked with a step only when the page is due a frame: the line it answered comes in with the
    // next step read
    let Some(drive) = drive.as_deref_mut() else { return };
    let line = drive.sim.hud_take();
    drive.sim.want_hud = false;
    let Some(view) = hud.view.as_ref().filter(|_| hud.shown) else { return };
    if line.starts_with('{') {
        eval(view, &format!("window.__lcHud&&window.__lcHud({line})"));
    }
    let hz: f32 = std::env::var("MONZAIRE_HUD_HZ").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
    let now = time.elapsed_secs();
    if hz <= 0.0 || now < *next {
        return;
    }
    *next = now + 1.0 / hz;
    drive.sim.want_hud = true;
}
