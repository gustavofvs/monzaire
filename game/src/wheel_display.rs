//! The steering wheel's screen and buttons, alive.
//! A car says in its car.json which parts of its wheel are the screen and the buttons:
//!   "wheel": { "screen": "STEER_lcd_020", "hide": ["STEER_part_023"],
//!              "buttons": { "STEER_part_026": "straight", "STEER_part_028": "boost", ... } }
//! The printed screen (and whatever is printed over it) is hidden and a live one takes its place: shift lights,
//! gear, speed, revs, lap time, the gap to the record, the tyres and the driver aids, drawn into a texture by its
//! own small UI camera. The buttons light up for what they stand for and sink in while their key is held:
//!   straight (X) lit while straight mode is on · auto (T) lit with the automatic gearbox · camera (C) flashes on a
//!   change · reset (R) · shift lit at the limiter · boost (Space) lit while held
use crate::menu::Settings;
use crate::modes::Timing;
use crate::{CameraMode, CarState, Drive};
use bevy::camera::RenderTarget;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use serde_json::Value;

/// Texture pixels per metre of screen (64 per cm)
const PX_PER_M: f32 = 6400.0;
const REV: usize = 15;
const GREEN: Color = Color::srgb(0.2, 1.0, 0.35);
const RED: Color = Color::srgb(1.0, 0.15, 0.1);
const BLUE: Color = Color::srgb(0.3, 0.55, 1.0);
const AMBER: Color = Color::srgb(1.0, 0.72, 0.15);

pub struct WheelDisplayPlugin;

impl Plugin for WheelDisplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (rig, update_screen, update_buttons).chain().after(crate::car_model::rig).run_if(in_state(crate::menu::AppState::Driving)));
    }
}

#[derive(Component)]
struct Led(usize);
#[derive(Component)]
enum Show {
    Gear,
    Speed,
    Rpm,
    Lap,
    Delta,
    Best,
    Tyre(usize),
    Aids,
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Straight,
    Auto,
    Camera,
    Reset,
    Shift,
    Boost,
}

impl Role {
    fn parse(s: &str) -> Option<(Role, Color)> {
        Some(match s {
            "straight" => (Role::Straight, BLUE),
            "auto" => (Role::Auto, Color::srgb(0.95, 0.95, 1.0)),
            "camera" => (Role::Camera, Color::srgb(1.0, 0.55, 0.1)),
            "reset" => (Role::Reset, Color::WHITE),
            "shift" => (Role::Shift, RED),
            "boost" => (Role::Boost, GREEN),
            _ => return None,
        })
    }
}

/// A button: what it does, its rest pose and its own material (so it can glow alone)
#[derive(Component)]
struct WheelButton {
    role: Role,
    rest: Transform,
    colour: Color,
    flash: f32,
}

fn text(s: &str, size: f32, weight: FontWeight, c: Color) -> impl Bundle {
    (Text::new(s), crate::menu::font(size, weight), TextColor(c))
}

/// The mesh entities of a node: itself, or its primitives
fn prims_of(e: Entity, children: &Query<&Children>, meshes: &Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>) -> Vec<Entity> {
    let mut v = Vec::new();
    if meshes.contains(e) {
        v.push(e);
    }
    if let Ok(cs) = children.get(e) {
        v.extend(cs.iter().filter(|c| meshes.contains(*c)));
    }
    v
}

#[derive(Resource, Default)]
pub struct WheelRigState {
    config: Option<Option<Value>>,
    done: bool,
}

/// Once the car's model is in: put the live screen on the wheel and wire the buttons
#[allow(clippy::too_many_arguments)]
fn rig(
    mut commands: Commands,
    settings: Res<Settings>,
    names: Query<(Entity, &Name)>,
    children: Query<&Children>,
    transforms: Query<&Transform>,
    parts: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    state: Option<ResMut<WheelRigState>>,
) {
    let mut state = match state {
        Some(s) => s,
        None => {
            commands.insert_resource(WheelRigState::default());
            return;
        }
    };
    if state.done {
        return;
    }
    let cfg = state.config.get_or_insert_with(|| {
        let (dir, _) = crate::paths::find_car_model_dir(&settings.car)?;
        let path = dir.join("car.json");
        let meta: Value = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok())?;
        meta.get("wheel").cloned()
    });
    let Some(cfg) = cfg.clone() else {
        state.done = true;
        return;
    };
    let find = |n: &str| names.iter().find(|(_, name)| name.as_str() == n).map(|(e, _)| e);
    let (Some(steer), Some(lcd)) = (find("STEER"), cfg["screen"].as_str().and_then(find)) else { return };
    // The screen's bounds, from its mesh (wait for it to load)
    let lcd_prims = prims_of(lcd, &children, &parts);
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for p in &lcd_prims {
        let Ok((mesh, _)) = parts.get(*p) else { continue };
        let Some(m) = meshes.get(&mesh.0) else { return };
        let Some(VertexAttributeValues::Float32x3(pos)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
        let t = transforms.get(*p).copied().unwrap_or_default();
        for v in pos {
            let w = t.transform_point(Vec3::from(*v));
            lo = lo.min(w);
            hi = hi.max(w);
        }
    }
    if lo.x > hi.x {
        return;
    }
    state.done = true;
    let node_t = transforms.get(lcd).copied().unwrap_or_default();
    let (lo, hi) = (node_t.transform_point(lo), node_t.transform_point(hi));
    commands.entity(lcd).insert(Visibility::Hidden);
    for h in cfg["hide"].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
        if let Some(e) = find(h) {
            commands.entity(e).insert(Visibility::Hidden);
        }
    }

    // The live screen: a quad over the printed one, a hair nearer the driver (the wheel faces -Z)
    let size = (hi - lo).truncate().max(Vec2::splat(0.01));
    let centre = Vec3::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, lo.z - 0.0012);
    let px = (size * PX_PER_M).round();
    let image = images.add(Image::new_target_texture(px.x as u32, px.y as u32, TextureFormat::Bgra8UnormSrgb, None));
    let cam = commands.spawn((crate::SessionEntity, Camera2d, Camera { order: -3, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() }, RenderTarget::Image(image.clone().into()))).id();
    let material = materials.add(StandardMaterial { base_color: Color::BLACK, emissive: LinearRgba::rgb(1.6, 1.6, 1.6), emissive_texture: Some(image.clone()), base_color_texture: Some(image), perceptual_roughness: 0.15, reflectance: 0.6, ..default() });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(size.x, size.y))),
        MeshMaterial3d(material),
        Transform::from_translation(centre).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        NotShadowCaster,
        NotShadowReceiver,
        ChildOf(steer),
    ));
    // What it shows, laid out in texture pixels
    let k = px.y / 352.0;
    let dim = Color::srgba(1.0, 1.0, 1.0, 0.45);
    commands
        .spawn((crate::SessionEntity, UiTargetCamera(cam), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(14.0 * k), Val::Px(10.0 * k)), row_gap: Val::Px(6.0 * k), ..default() }))
        .with_children(|s| {
            // Shift lights: green, red, blue
            s.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(6.0 * k), justify_content: JustifyContent::Center, ..default() }).with_children(|r| {
                for i in 0..REV {
                    r.spawn((Led(i), Node { width: Val::Px(28.0 * k), height: Val::Px(18.0 * k), border_radius: BorderRadius::all(Val::Px(9.0 * k)), ..default() }, BackgroundColor(Color::srgb(0.08, 0.08, 0.09))));
                }
            });
            s.spawn(Node { flex_direction: FlexDirection::Row, flex_grow: 1.0, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                // Left: speed and revs
                r.spawn(Node { flex_direction: FlexDirection::Column, width: Val::Px(170.0 * k), row_gap: Val::Px(2.0 * k), ..default() }).with_children(|c| {
                    c.spawn(text("km/h", 20.0 * k, FontWeight::MEDIUM, dim));
                    c.spawn((Show::Speed, text("0", 56.0 * k, FontWeight::BOLD, Color::WHITE)));
                    c.spawn(text("rpm", 20.0 * k, FontWeight::MEDIUM, dim));
                    c.spawn((Show::Rpm, text("0", 36.0 * k, FontWeight::SEMIBOLD, Color::WHITE)));
                });
                // Middle: the gear
                r.spawn((Show::Gear, text("N", 170.0 * k, FontWeight::BOLD, Color::WHITE)));
                // Right: lap, gap to the record, record
                r.spawn(Node { flex_direction: FlexDirection::Column, width: Val::Px(170.0 * k), align_items: AlignItems::FlexEnd, row_gap: Val::Px(2.0 * k), ..default() }).with_children(|c| {
                    c.spawn((Show::Lap, text("-:--.---", 32.0 * k, FontWeight::SEMIBOLD, Color::WHITE)));
                    c.spawn((Show::Delta, text("", 44.0 * k, FontWeight::BOLD, GREEN)));
                    c.spawn((Show::Best, text("", 22.0 * k, FontWeight::MEDIUM, dim)));
                });
            });
            // Bottom: tyre temperatures and aids
            s.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0 * k), ..default() }).with_children(|t| {
                    for i in 0..4 {
                        t.spawn((Node { padding: UiRect::axes(Val::Px(8.0 * k), Val::Px(2.0 * k)), border_radius: BorderRadius::all(Val::Px(6.0 * k)), ..default() }, BackgroundColor(Color::srgb(0.1, 0.1, 0.12)))).with_children(|b| {
                            b.spawn((Show::Tyre(i), text("--", 24.0 * k, FontWeight::BOLD, Color::WHITE)));
                        });
                    }
                });
                r.spawn((Show::Aids, text("", 24.0 * k, FontWeight::SEMIBOLD, AMBER)));
            });
        });

    // The buttons: each gets its own copy of its material, to glow alone
    for (name, role) in cfg["buttons"].as_object().into_iter().flatten() {
        let (Some(e), Some((role, colour))) = (find(name), role.as_str().and_then(Role::parse)) else { continue };
        for p in prims_of(e, &children, &parts) {
            if let Ok((_, m)) = parts.get(p) {
                if let Some(copy) = materials.get(&m.0).cloned() {
                    commands.entity(p).insert(MeshMaterial3d(materials.add(copy)));
                }
            }
        }
        commands.entity(e).insert(WheelButton { role, rest: transforms.get(e).copied().unwrap_or_default(), colour, flash: 0.0 });
    }
}

fn tyre_colour(t: f32) -> Color {
    if t < 70.0 {
        BLUE
    } else if t < 105.0 {
        GREEN
    } else if t < 118.0 {
        AMBER
    } else {
        RED
    }
}

fn update_screen(drive: Res<Drive>, timing: Res<Timing>, settings: Res<Settings>, time: Res<Time>, mut leds: Query<(&Led, &mut BackgroundColor)>, mut shows: Query<(&Show, &mut Text, &mut TextColor)>) {
    let f = &drive.frame;
    let lim = f.limiter_rpm.max(1.0);
    let lit = ((f.rpm / lim - 0.6) / 0.37).clamp(0.0, 1.0) * REV as f32;
    let flash = f.rpm > lim * 0.975;
    let blink = (time.elapsed_secs() * 14.0).sin() > 0.0;
    for (l, mut bg) in &mut leds {
        let on = if l.0 < 5 { GREEN } else if l.0 < 10 { RED } else { BLUE };
        bg.0 = if flash {
            if blink { BLUE } else { Color::srgb(0.08, 0.08, 0.09) }
        } else if (l.0 as f32) < lit {
            on
        } else {
            Color::srgb(0.08, 0.08, 0.09)
        };
    }
    let aid = |n: &str, v: i32| match v {
        x if x < 0 => format!("{n} A"),
        0 => format!("{n} -"),
        x => format!("{n} {x}"),
    };
    for (s, mut t, mut c) in &mut shows {
        let v: String = match s {
            Show::Gear => match f.gear {
                -1 => "R".into(),
                0 => "N".into(),
                g => g.to_string(),
            },
            Show::Speed => format!("{:.0}", f.speed_ms * 3.6),
            Show::Rpm => format!("{:.0}", (f.rpm / 10.0).round() * 10.0),
            Show::Lap => crate::fmt_time(timing.lap_time(drive.elapsed)),
            Show::Delta => match timing.delta() {
                Some(g) => {
                    c.0 = if g < 0.0 { GREEN } else { RED };
                    format!("{}{:.2}", if g < 0.0 { "-" } else { "+" }, g.abs())
                }
                None => String::new(),
            },
            Show::Best => timing.best_time().map(|b| crate::fmt_time(Some(b))).unwrap_or_default(),
            Show::Tyre(i) => {
                c.0 = tyre_colour(f.tyre_temp_c[*i]);
                format!("{:.0}", f.tyre_temp_c[*i])
            }
            Show::Aids => format!("{}  {}  {}", aid("TC", settings.tc_level), aid("ABS", settings.abs_level), if f.auto_gearbox { "AUTO" } else { "MAN" }),
        };
        if t.0 != v {
            t.0 = v;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_buttons(
    keys: Res<ButtonInput<KeyCode>>,
    drive: Res<Drive>,
    car: Res<CarState>,
    camera: Res<CameraMode>,
    time: Res<Time>,
    mut buttons: Query<(&mut WheelButton, &mut Transform, &Children)>,
    prims: Query<&MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last_camera: Local<Option<CameraMode>>,
) {
    let f = &drive.frame;
    let changed = last_camera.is_some_and(|c| c != *camera);
    *last_camera = Some(*camera);
    let dt = time.delta_secs();
    for (mut b, mut tr, kids) in &mut buttons {
        let (lit, held) = match b.role {
            Role::Straight => (car.straight_mode, keys.pressed(KeyCode::KeyX)),
            Role::Auto => (f.auto_gearbox, keys.pressed(KeyCode::KeyT)),
            Role::Camera => {
                if changed {
                    b.flash = 1.0;
                }
                (b.flash > 0.0, keys.pressed(KeyCode::KeyC))
            }
            Role::Reset => (keys.pressed(KeyCode::KeyR), keys.pressed(KeyCode::KeyR)),
            Role::Shift => (f.rpm > f.limiter_rpm.max(1.0) * 0.97, keys.pressed(KeyCode::KeyE)),
            Role::Boost => (keys.pressed(KeyCode::Space), keys.pressed(KeyCode::Space)),
        };
        b.flash = (b.flash - dt * 2.5).max(0.0);
        // Pressed in 1.5 mm, away from the driver
        *tr = b.rest.with_translation(b.rest.translation + Vec3::Z * if held { 0.0015 } else { 0.0 });
        let glow = if lit { 6.0 } else { 0.0 };
        let want = LinearRgba::from(b.colour) * glow;
        for k in kids.iter() {
            if let Ok(m) = prims.get(k) {
                if materials.get(&m.0).is_some_and(|mat| mat.emissive != want) {
                    if let Some(mut mat) = materials.get_mut(&m.0) {
                        mat.emissive = want;
                    }
                }
            }
        }
    }
}
