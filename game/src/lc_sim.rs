//! LibreCorsa's car physics, run as it is: `sim-js/` holds its TypeScript (MIT, commit 70b4bf7fb) bundled into
//! `lc_sim.cjs`, and `server.cjs` serves it to the game over a line protocol on a Node child process.
//!
//! One call a frame: the controls go in, the car's pose, wheels and telemetry come out. Edit the physics in
//! `sim-js/src`, run `npm run build` there, and the game drives the new car.

use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};

/// The controls of one frame, as LibreCorsa's drive session hands them to the car
#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub throttle: f32,
    pub brake: f32,
    /// The controller's raw left stick (−1..1, + right); `None` with no controller
    pub stick: Option<f32>,
    /// The steering keys' direction: −1 left, 0, +1 right
    pub keys: f32,
    pub shift_up: bool,
    pub shift_down: bool,
    /// Straight-line mode (X) toggled this frame
    pub aero: bool,
    /// Overtake / boost held
    pub boost: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Wheel {
    /// Bottom of the tyre in the car frame (+X left, +Y up, +Z forward)
    pub contact: [f32; 3],
    pub loaded_radius: f32,
    pub deflection: f32,
    /// Lateral force in the wheel frame (N, + left)
    pub fy: f32,
    pub carcass_x: f32,
    pub carcass_y: f32,
    /// Spin (rad/s)
    pub spin_vel: f32,
    pub fz: f32,
    pub slide_speed: f32,
    pub combined_slip: f32,
}

/// The car after a frame. Arrays by corner are FL, FR, RL, RR (the game's order)
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub speed_ms: f32,
    pub rpm: f32,
    pub gear: i32,
    /// Road-wheel angle over the lock, −1..1 (+ right)
    pub steering: f32,
    pub lat_g: f32,
    pub long_g: f32,
    pub ers_pct: f32,
    /// Position on the lap 0..1 (negative: off the circuit's map)
    pub progress: f32,
    pub auto_gearbox: bool,
    pub tyre_temp_c: [f32; 4],
    pub tyre_wear_pct: [f32; 4],
    pub throttle: f32,
    pub brake: f32,
    pub x_mode: bool,
    pub limiter_rpm: f32,
    pub wheels: [Wheel; 4],
    /// The DualSense: 0 none, 1 Bluetooth, 2 USB
    pub pad: u8,
    /// A gear change this frame (the HD haptics knock)
    pub shift: bool,
    /// LibreCorsa's HD haptics levels (`haptics::KEYS` of them)
    pub haptics: [f32; 15],
    /// FL, FR, RL, RR, 0..1
    pub grain: [f32; 4],
    pub blister: [f32; 4],
    pub flat_spot: [f32; 4],
    /// Tread temperature in three bands (left, middle, right as seen from behind), FL, FR, RL, RR
    pub bands: [[f32; 3]; 4],
    pub psi: [f32; 4],
    pub psi_optimal: [f32; 4],
    /// The tread's working window (°C)
    pub temp_window: [f32; 2],
    pub brake_c: [f32; 4],
    pub brake_core_c: [f32; 4],
    pub dirt: [f32; 4],
    pub mguk_kw: f32,
    pub boost: bool,
    /// Steering torque, −1..1, and whether it clips
    pub ffb: f32,
    pub ffb_clip: bool,
    pub off_track: bool,
    pub audio: AudioFeed,
}

/// What LibreCorsa's `CarAudio` gives its sound bank from the physics, beyond the basics. Wheels FL, FR, RL, RR
#[derive(Clone, Copy, Default, Debug)]
pub struct AudioFeed {
    /// Turbo gauge, bar absolute (1 with no boost)
    pub boost_bar: f32,
    pub tc_active: bool,
    /// The share of the throttle traction control takes away, 0..1
    pub tc_cut: f32,
    /// The engine stopped, or the car running on its electric motor alone
    pub stalled: bool,
    /// Mean driven-shaft speed (rad/s) and the torque they carry (Nm), where the physics gives them
    pub driveshaft: Option<(f32, f32)>,
    pub mgu_rpm: Option<f32>,
    /// The suspension's mean travel speed (m/s)
    pub suspension_ms: f32,
    /// MGU-K power (kW, either sign)
    pub mguk_kw: f32,
    pub slip_ratio: [f32; 4],
    pub slip_angle_deg: [f32; 4],
    pub load_n: [f32; 4],
}

/// One sample of the circuit: centre, unit vectors (right across the road, up) and the widths LibreCorsa gives it
#[derive(Clone, Debug)]
pub struct Sample {
    pub s: f32,
    pub p: [f32; 3],
    pub t: [f32; 3],
    pub b: [f32; 3],
    pub w: f32,
    pub kerb_left: bool,
    pub kerb_right: bool,
    pub runoff: [f32; 2],
    pub gravel: [f32; 2],
    pub wall: [f32; 2],
    /// Heights across the road at −12, −8, −5, −2.5, 0, 2.5, 5, 8, 12 m (+ right)
    pub y: Option<[f32; 9]>,
}

pub struct TrackInfo {
    pub length: f32,
    pub samples: Vec<Sample>,
    pub lock_deg: f32,
}

pub struct LcProcess {
    child: Child,
    stdin: ChildStdin,
    /// The physics' answers, line by line, read on a thread of their own: a frame never waits on them
    rx: std::sync::Mutex<Receiver<String>>,
    /// Answers of the step in flight read so far, and the time owed to the physics since the last step sent
    got: Vec<String>,
    owed: f32,
    started: bool,
    /// The step in flight's length, and the car's velocity over the last step read (to carry it on a frame the
    /// physics is still busy)
    in_flight: f32,
    vel: [f32; 3],
    line: String,
    /// A step sent and not read yet (and the race frame asked with it): the physics runs while the game draws
    pending: bool,
    pending_race: bool,
    last: Frame,
    race_line: String,
    /// LibreCorsa's telemetry asked with each step, for its HUD page (`T`), and the last one read
    pub want_hud: bool,
    pending_hud: bool,
    hud_line: String,
    car_fields: usize,
    wheel_fields: usize,
    haptic_fields: usize,
}

/// `sim-js/`: `MONZAIRE_SIM_JS`, beside the executable, inside a macOS bundle, or beside the game's sources
fn sim_dir() -> PathBuf {
    if let Ok(d) = std::env::var("MONZAIRE_SIM_JS") {
        return d.into();
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join("sim-js");
            if beside.join("server.cjs").exists() {
                return beside;
            }
            let mac_res = dir.join("../Resources/sim-js");
            if mac_res.join("server.cjs").exists() {
                return mac_res;
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../sim-js")
}

/// Node: `MONZAIRE_NODE`, bundled `runtime/node(.exe)`, `PATH`, or the usual install folders per OS
fn node() -> PathBuf {
    let exe_name = if cfg!(target_os = "windows") { "node.exe" } else { "node" };
    if let Ok(n) = std::env::var("MONZAIRE_NODE") {
        let p = PathBuf::from(n);
        if !p.as_os_str().is_empty() {
            return p;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled = dir.join("runtime").join(exe_name);
            if bundled.exists() {
                return bundled;
            }
            let mac_res = dir.join("../Resources/runtime").join(exe_name);
            if mac_res.exists() {
                return mac_res;
            }
        }
    }
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    #[cfg(target_os = "windows")]
    {
        if let Ok(pf) = std::env::var("ProgramFiles") {
            dirs.push(PathBuf::from(pf).join("nodejs"));
        }
        dirs.push(PathBuf::from(r"C:\Program Files\nodejs"));
    }
    #[cfg(not(target_os = "windows"))]
    {
        let home = std::env::var("HOME").unwrap_or_default();
        dirs.extend([format!("{home}/.local/node/bin"), "/opt/homebrew/bin".into(), "/usr/local/bin".into()].map(PathBuf::from));
    }
    dirs.into_iter().map(|d| d.join(exe_name)).find(|p| p.exists()).unwrap_or_else(|| exe_name.into())
}

fn f(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn f3(v: &Value) -> [f32; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

impl LcProcess {
    /// `track`: an imported or bundled circuit's folder, else the built-in RISE Motordrome
    pub fn start(track: Option<&std::path::Path>, car: &str) -> Result<Self, String> {
        let dir = sim_dir();
        if !dir.join("lc_sim.cjs").exists() {
            return Err(format!("{} has no lc_sim.cjs: run `npm install && npm run build` there", dir.display()));
        }
        let mut cmd = Command::new(node());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        match track {
            Some(t) => cmd.env("MONZAIRE_TRACK", t),
            None => cmd.env_remove("MONZAIRE_TRACK"),
        };
        cmd.env("MONZAIRE_CAR", car);
        // A converted car's folder: its car.json may give its own physics (a patch on one of the vehicle models)
        if let Some(car_dir) = crate::paths::find_car_dir(car).filter(|d| d.join("car.json").exists()) {
            cmd.env("MONZAIRE_CAR_DIR", &car_dir);
        } else {
            cmd.env_remove("MONZAIRE_CAR_DIR");
        }
        let mut child = cmd
            .arg("server.cjs")
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("could not start Node for the physics: {e}"))?;
        let stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || loop {
            let mut l = String::new();
            if stdout.read_line(&mut l).unwrap_or(0) == 0 || tx.send(l.trim_end().to_string()).is_err() {
                break;
            }
        });
        Ok(Self { child, stdin, rx: std::sync::Mutex::new(rx), got: Vec::new(), owed: 0.0, started: false, in_flight: 0.0, vel: [0.0; 3], line: String::new(), pending: false, pending_race: false, last: Frame::default(), race_line: String::new(), want_hud: false, pending_hud: false, hud_line: String::new(), car_fields: 28, wheel_fields: 12, haptic_fields: 0 })
    }

    fn call(&mut self, cmd: &str) -> &str {
        self.collect();
        let _ = writeln!(self.stdin, "{cmd}");
        let _ = self.stdin.flush();
        self.line = self.read();
        if self.line.starts_with("err") {
            eprintln!("physics: {}", self.line.trim());
        }
        self.line.trim_end()
    }

    pub fn track(&mut self) -> TrackInfo {
        let v: Value = serde_json::from_str(self.call("I")).expect("the circuit from the physics");
        self.car_fields = v["carFields"].as_u64().unwrap_or(28) as usize;
        self.wheel_fields = v["wheelFields"].as_u64().unwrap_or(12) as usize;
        self.haptic_fields = v["hapticFields"].as_u64().unwrap_or(0) as usize;
        let samples = v["samples"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| Sample {
                s: f(&s["s"]),
                p: f3(&s["p"]),
                t: f3(&s["t"]),
                b: f3(&s["b"]),
                w: f(&s["w"]),
                kerb_left: s["kL"].as_i64() == Some(1),
                kerb_right: s["kR"].as_i64() == Some(1),
                runoff: [f(&s["rL"]), f(&s["rR"])],
                gravel: [f(&s["gL"]), f(&s["gR"])],
                wall: [f(&s["wL"]), f(&s["wR"])],
                y: s["y"].as_array().filter(|a| a.len() == 9).map(|a| std::array::from_fn(|k| f(&a[k]))),
            })
            .collect();
        TrackInfo { length: f(&v["length"]), samples, lock_deg: f(&v["lockDeg"]) }
    }

    fn step_cmd(dt: f32, c: &Controls) -> String {
        let b = |x: bool| if x { 1 } else { 0 };
        let stick = c.stick.map_or("NaN".to_string(), |s| s.to_string());
        format!("S {dt} {} {} {stick} {} {} {} {} {}", c.throttle, c.brake, c.keys, b(c.shift_up), b(c.shift_down), b(c.aero), b(c.boost))
    }

    /// One line from the physics
    fn read(&mut self) -> String {
        self.rx.get_mut().unwrap().recv().unwrap_or_else(|_| panic!("the physics process stopped (see the messages above)"))
    }

    /// How many lines the step in flight answers with
    fn expected(&self) -> usize {
        1 + self.pending_race as usize + self.pending_hud as usize
    }

    /// The step in flight's answers are all in: taken
    fn take_answers(&mut self) {
        let mut it = std::mem::take(&mut self.got).into_iter();
        let l = it.next().unwrap_or_default();
        let before = self.last.position;
        self.last = self.parse(&l);
        let p = self.last.position;
        self.vel = if self.started && self.in_flight > 1e-4 {
            let v = [(p[0] - before[0]) / self.in_flight, (p[1] - before[1]) / self.in_flight, (p[2] - before[2]) / self.in_flight];
            // A reset or a recovery moves the car: no velocity out of that
            if v.iter().all(|x| x.is_finite()) && v[0] * v[0] + v[1] * v[1] + v[2] * v[2] < 150.0 * 150.0 { v } else { [0.0; 3] }
        } else {
            [0.0; 3]
        };
        if self.pending_race {
            self.race_line = it.next().unwrap_or_default();
        }
        if self.pending_hud {
            self.hud_line = it.next().unwrap_or_default();
        }
        self.pending = false;
        self.pending_race = false;
        self.pending_hud = false;
        self.started = true;
    }

    /// Reads the answers of the step in flight, if one is, waiting for them
    fn collect(&mut self) {
        if !self.pending {
            return;
        }
        while self.got.len() < self.expected() {
            let l = self.read();
            self.got.push(l);
        }
        self.take_answers();
    }

    /// The step in flight has answered (without waiting)
    fn poll(&mut self) -> bool {
        while self.got.len() < self.expected() {
            match self.rx.get_mut().unwrap().try_recv() {
                Ok(l) => self.got.push(l),
                Err(TryRecvError::Empty) => return false,
                Err(TryRecvError::Disconnected) => panic!("the physics process stopped (see the messages above)"),
            }
        }
        self.take_answers();
        true
    }

    /// Steps the physics without ever holding the frame up: the physics works on its step while the game draws, and a
    /// frame that finds it still busy draws the last state again; the time it missed goes into the next step, so the
    /// physics keeps real time whatever the frame rate. With `race`, the race frame comes back with each step.
    pub fn step_ahead(&mut self, dt: f32, c: &Controls, race: bool) -> Frame {
        self.owed += dt;
        if self.pending {
            // The very first answer is waited for: nothing to draw before it
            if !self.started {
                self.collect();
            } else if !self.poll() {
                // Still busy: the car carried on at its speed for the time since that step went out
                let mut f = self.last;
                for k in 0..3 {
                    f.position[k] += self.vel[k] * self.owed;
                }
                return f;
            }
        }
        let step = self.owed.min(0.1);
        self.owed = 0.0;
        self.in_flight = step;
        let _ = writeln!(self.stdin, "{}", Self::step_cmd(step, c));
        if race {
            let _ = writeln!(self.stdin, "F");
        }
        if self.want_hud {
            let _ = writeln!(self.stdin, "T");
        }
        let _ = self.stdin.flush();
        self.pending = true;
        self.pending_race = race;
        self.pending_hud = self.want_hud;
        if !self.started {
            self.collect();
        }
        self.last
    }

    /// LibreCorsa's telemetry (JSON) that came with the last step read, once
    pub fn hud_take(&mut self) -> String {
        std::mem::take(&mut self.hud_line)
    }

    /// The circuit for LibreCorsa's HUD map (JSON)
    pub fn hud_map(&mut self) -> String {
        self.call("M").to_string()
    }

    /// The race frame that came with the last step read
    pub fn race_line(&self) -> &str {
        &self.race_line
    }

    pub fn step(&mut self, dt: f32, c: &Controls) -> Frame {
        let cmd = Self::step_cmd(dt, c);
        let l = self.call(&cmd).to_string();
        self.last = self.parse(&l);
        self.last
    }

    fn parse(&self, line: &str) -> Frame {
        let (cf, wf) = (self.car_fields, self.wheel_fields);
        let n: Vec<f32> = line.split(',').map(|x| x.parse().unwrap_or(0.0)).collect();
        if n.len() < cf + 4 * wf {
            return Frame::default();
        }
        let h = cf + 4 * wf;
        let has_pad = self.haptic_fields >= 17 && n.len() >= h + 17;
        let ty = h + self.haptic_fields;
        let tyre = |b: usize, k: usize| n.get(ty + b + k).copied().unwrap_or(0.0);
        let a4 = |k: usize| [n[k], n[k + 1], n[k + 2], n[k + 3]];
        // The sim orders the wheels FR, FL, RR, RL: the game's corner i is the sim's i ^ 1
        let wheels = std::array::from_fn(|i| {
            let o = cf + (i ^ 1) * wf;
            Wheel {
                contact: [n[o], n[o + 1], n[o + 2]],
                loaded_radius: n[o + 3],
                deflection: n[o + 4],
                fy: n[o + 5],
                carcass_x: n[o + 6],
                carcass_y: n[o + 7],
                spin_vel: n[o + 8],
                fz: n[o + 9],
                slide_speed: n[o + 10],
                combined_slip: n[o + 11],
            }
        });
        Frame {
            position: [n[0], n[1], n[2]],
            rotation: a4(3),
            speed_ms: n[7],
            rpm: n[8],
            gear: n[9] as i32,
            steering: n[10],
            lat_g: n[11],
            long_g: n[12],
            ers_pct: n[13],
            progress: n[14],
            auto_gearbox: n[15] > 0.5,
            tyre_temp_c: a4(16),
            tyre_wear_pct: a4(20),
            throttle: n[24],
            brake: n[25],
            x_mode: n[26] > 0.5,
            limiter_rpm: n[27],
            wheels,
            pad: if has_pad { n[h] as u8 } else { 0 },
            shift: has_pad && n[h + 1] > 0.5,
            haptics: std::array::from_fn(|k| if has_pad { n[h + 2 + k] } else { 0.0 }),
            grain: std::array::from_fn(|k| tyre(0, k)),
            blister: std::array::from_fn(|k| tyre(4, k)),
            flat_spot: std::array::from_fn(|k| tyre(8, k)),
            bands: std::array::from_fn(|i| std::array::from_fn(|k| tyre(12 + i * 3 + k, 0))),
            psi: std::array::from_fn(|k| tyre(24, k)),
            psi_optimal: std::array::from_fn(|k| tyre(28, k)),
            temp_window: [tyre(32, 0), tyre(33, 0)],
            brake_c: std::array::from_fn(|k| tyre(34, k)),
            brake_core_c: std::array::from_fn(|k| tyre(38, k)),
            dirt: std::array::from_fn(|k| tyre(42, k)),
            mguk_kw: tyre(46, 0),
            boost: tyre(47, 0) > 0.5,
            ffb: tyre(48, 0),
            ffb_clip: tyre(49, 0) > 0.5,
            off_track: tyre(50, 0) > 0.5,
            audio: AudioFeed {
                boost_bar: tyre(51, 0),
                tc_active: tyre(52, 0) > 0.5,
                tc_cut: tyre(53, 0).clamp(0.0, 1.0),
                stalled: tyre(54, 0) > 0.5,
                driveshaft: (tyre(55, 0) > 0.5).then(|| (tyre(56, 0), tyre(57, 0))),
                mgu_rpm: (tyre(58, 0) > 0.5).then(|| tyre(59, 0)),
                suspension_ms: tyre(60, 0),
                mguk_kw: tyre(46, 0),
                slip_ratio: std::array::from_fn(|k| tyre(61, k)),
                slip_angle_deg: std::array::from_fn(|k| tyre(65, k)),
                load_n: std::array::from_fn(|k| tyre(69, k)),
            },
        }
    }

    /// A knock from the traffic (world deltas: position m, velocity m/s, yaw rate rad/s + counter-clockwise from
    /// above). Unanswered, so it goes out between pipelined steps and lands before the next one
    pub fn bump(&mut self, dx: f32, dz: f32, dvx: f32, dvz: f32, dyaw: f32) {
        let _ = writeln!(self.stdin, "K {dx:.4} {dz:.4} {dvx:.4} {dvz:.4} {dyaw:.4}");
        let _ = self.stdin.flush();
    }

    /// Back on the start grid
    pub fn reset(&mut self) {
        self.call("R");
    }

    /// Back on the track where the car is, standing
    pub fn recover(&mut self) {
        self.call("V");
    }

    pub fn set_autopilot(&mut self, on: bool) {
        self.call(if on { "A 1" } else { "A 0" });
    }

    /// The game's HD haptics stream plays on the pad (LibreCorsa's feedback then leaves the rumble emulation off)
    pub fn set_hd_haptics(&mut self, on: bool) {
        self.call(if on { "H 1" } else { "H 0" });
    }

    /// The menu's settings (aids, the DualSense), one JSON object: see `configure` in sim-js/entry.ts
    pub fn configure(&mut self, json: &str) {
        let r = self.call(&format!("C {json}")).to_string();
        if r.starts_with("err") {
            eprintln!("physics settings: {r}");
        }
    }

    /// Whether the player is driving (a paused session leaves the pad's effects off)
    pub fn set_driving(&mut self, on: bool) {
        self.call(if on { "D 1" } else { "D 0" });
    }

    /// Triggers free, motors still, lights off
    pub fn quiet_pad(&mut self) {
        self.call("Q");
    }

    /// A race against the AI field (`json`: opponents, laps, skill, grid)
    pub fn start_race(&mut self, json: &str) {
        let _ = self.call(&format!("P {json}"));
    }

    /// This frame's race, as JSON
    pub fn race_frame(&mut self) -> &str {
        self.call("F")
    }

    pub fn end_race(&mut self) {
        let _ = self.call("E");
    }

    pub fn set_auto_gearbox(&mut self, on: bool) {
        self.call(if on { "G 1" } else { "G 0" });
    }
}

impl Drop for LcProcess {
    fn drop(&mut self) {
        self.quiet_pad();
        let _ = self.child.kill();
    }
}
