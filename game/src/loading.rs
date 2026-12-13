//! The loading screen between the menu and the track: black, the circuit drawn big in white on the right, its name,
//! the car and the session low left, a bar of segments that fills as the car and the scenery arrive, and a tip.
//! The physics (and so a race's start lights) wait until it has gone.
use crate::lc_track::Circuit;
use crate::menu::{AppState, Menu, Settings};
use crate::modes::Mode;
use bevy::prelude::*;

const ACCENT: Color = Color::srgb(0.25, 0.8, 1.0);
const WHITE: Color = Color::srgb(0.97, 0.98, 1.0);
const DIM: Color = Color::srgba(0.92, 0.95, 1.0, 0.6);
const FAINT: Color = Color::srgba(0.92, 0.95, 1.0, 0.38);
const OFF: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
const SEGS: usize = 30;
/// Shown at least this long, so it reads as a screen and not a flash
const MIN_S: f32 = 1.6;
/// Given up on after this long: whatever is still loading pops in on track
const MAX_S: f32 = 30.0;
const FADE_S: f32 = 0.45;

/// While on, the physics waits
#[derive(Resource, Default)]
pub struct Loading {
    pub on: bool,
    t: f32,
    shown: f32,
    fading: Option<f32>,
}

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Loading>()
            .add_systems(OnEnter(AppState::Driving), show.after(crate::setup))
            .add_systems(Update, progress.run_if(in_state(AppState::Driving)))
            .add_systems(OnExit(AppState::Driving), hide);
    }
}

#[derive(Component)]
struct Screen;
#[derive(Component)]
struct Seg(usize);
#[derive(Component)]
struct Status;
/// Text on this screen (it fades with it)
#[derive(Component)]
struct Ink;

const TIPS: [&str; 6] = [
    "Freie em linha reta e solte o freio aos poucos ao entrar na curva.",
    "Pneu frio escorrega: dê uma volta firme antes de atacar.",
    "Na largada, segure o giro alto e solte a embreagem quando as luzes apagarem.",
    "A zebra alta desequilibra o carro: use só a parte baixa.",
    "Atrás de outro carro você ganha vácuo na reta e perde pressão na curva.",
    "Na saída lenta, acelere só quando o volante já estiver voltando.",
];

fn text(s: impl Into<String>, size: f32, w: FontWeight, c: Color) -> (Text, TextFont, TextColor, Ink) {
    (Text::new(s), crate::menu::font(size, w), TextColor(c), Ink)
}

fn show(mut commands: Commands, mut loading: ResMut<Loading>, settings: Res<Settings>, menu: Res<Menu>, circuit: Option<Res<Circuit>>, time: Res<Time>) {
    *loading = Loading { on: true, ..default() };
    let track = crate::menu::track_info(&settings.track);
    let car = crate::menu::car_info(&settings.car);
    let racing = menu.mode == Mode::Race || std::env::var("MONZAIRE_RACE").is_ok();
    let session = if racing {
        format!("CORRIDA   ·   {} VOLTAS   ·   {} RIVAIS", settings.race_laps, settings.race_opponents)
    } else {
        match menu.mode {
            Mode::Career(_) => "CARREIRA".to_string(),
            _ => "TIME ATTACK".to_string(),
        }
    };
    let tip = TIPS[(time.elapsed_secs() * 1000.0) as usize % TIPS.len()];
    commands
        .spawn((Screen, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.0, 0.0, 0.0)), GlobalZIndex(50)))
        .with_children(|root| {
            root.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(54.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|t| {
                t.spawn((Node { width: Val::Px(4.0), height: Val::Px(20.0), ..default() }, BackgroundColor(ACCENT)));
                t.spawn(text("MONZAIRE", 19.0, FontWeight::BOLD, WHITE));
            });
            // The circuit, big, on the right
            if let Some(c) = circuit.as_deref().filter(|c| !c.samples.is_empty()) {
                let (w, h) = (620.0, 460.0);
                let (min, max) = c.samples.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), s| (a.min(Vec2::new(s.p[0], s.p[2])), b.max(Vec2::new(s.p[0], s.p[2]))));
                let span = (max - min).max(Vec2::splat(1.0));
                let k = (w / span.x).min(h / span.y);
                let off = Vec2::new(w, h) / 2.0 - span * k / 2.0;
                root.spawn(Node { position_type: PositionType::Absolute, right: Val::Px(110.0), top: Val::Percent(16.0), width: Val::Px(w), height: Val::Px(h), ..default() }).with_children(|m| {
                    let n = c.samples.len();
                    let dots = 420;
                    for i in 0..dots {
                        let s = &c.samples[i * n / dots];
                        let q = off + Vec2::new(s.p[0] - min.x, s.p[2] - min.y) * k;
                        // Mirrored in x: seen from above
                        let x = w - q.x;
                        let start = i == 0;
                        let d = if start { 12.0 } else { 5.0 };
                        m.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(x - d / 2.0), top: Val::Px(q.y - d / 2.0), width: Val::Px(d), height: Val::Px(d), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(if start { ACCENT } else { WHITE })));
                    }
                });
            }
            // Where, with what, and the bar
            root.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(90.0), right: Val::Px(90.0), bottom: Val::Px(70.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() }).with_children(|c| {
                c.spawn(text(session, 14.0, FontWeight::BOLD, ACCENT));
                c.spawn(text(track.name.clone(), 84.0, FontWeight::BOLD, WHITE));
                c.spawn(text(format!("{}   ·   {}", track.place, car.name), 18.0, FontWeight::MEDIUM, DIM));
                c.spawn(Node { height: Val::Px(34.0), ..default() });
                c.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                    r.spawn((Status, text("Carregando a pista", 13.0, FontWeight::BOLD, FAINT)));
                    r.spawn(text(format!("Dica: {tip}"), 13.0, FontWeight::MEDIUM, DIM));
                });
                c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(4.0), height: Val::Px(8.0), ..default() }).with_children(|b| {
                    for i in 0..SEGS {
                        b.spawn((Seg(i), Node { flex_grow: 1.0, height: Val::Percent(100.0), ..default() }, BackgroundColor(OFF)));
                    }
                });
            });
        });
}

#[allow(clippy::type_complexity)]
fn progress(
    mut commands: Commands,
    time: Res<Time>,
    mut loading: ResMut<Loading>,
    assets: Res<AssetServer>,
    rigged: Res<crate::car_model::Rigged>,
    roots: Query<&WorldAssetRoot>,
    screens: Query<Entity, With<Screen>>,
    mut segs: Query<(&Seg, &mut BackgroundColor)>,
    mut status: Query<&mut Text, With<Status>>,
    mut fades: Query<&mut BackgroundColor, (With<Screen>, Without<Seg>)>,
    mut colours: Query<&mut TextColor, With<Ink>>,
) {
    if screens.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let before = loading.t;
    loading.t += dt;
    // The screenshot run also takes a picture of this screen
    if before < 1.2 && loading.t >= 1.2 {
        if let Ok(dir) = std::env::var("MONZAIRE_SHOTS") {
            let _ = std::fs::create_dir_all(&dir);
            commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(format!("{dir}/loading.png")));
        }
    }
    if let Some(f) = loading.fading.as_mut() {
        *f += dt;
        let a = (1.0 - *f / FADE_S).clamp(0.0, 1.0);
        for mut bg in &mut fades {
            bg.0 = Color::srgba(0.0, 0.0, 0.0, a);
        }
        // Everything on the screen fades with it
        for mut c in &mut colours {
            c.0 = c.0.with_alpha(c.0.alpha().min(a));
        }
        for (_, mut bg) in &mut segs {
            bg.0 = bg.0.with_alpha(bg.0.alpha().min(a));
        }
        if *f >= FADE_S {
            for e in &screens {
                commands.entity(e).despawn();
            }
            loading.fading = None;
        }
        return;
    }
    let total = roots.iter().count().max(1);
    let done = roots.iter().filter(|r| assets.is_loaded_with_dependencies(r.0.id())).count();
    let ready = rigged.0 && done == roots.iter().count();
    // The bar: the scenery's share, the car last; never ahead of the clock's minimum
    let share = (done as f32 / total as f32) * 0.85 + if rigged.0 { 0.15 } else { 0.0 };
    let target = share.min(loading.t / MIN_S);
    loading.shown += (target - loading.shown) * (1.0 - (-dt * 6.0).exp());
    let lit = (loading.shown * SEGS as f32).round() as usize;
    for (s, mut bg) in &mut segs {
        bg.0 = if s.0 < lit { WHITE } else { OFF };
    }
    for mut t in &mut status {
        let s = if !rigged.0 { "Preparando o carro" } else if done < roots.iter().count() { "Carregando o cenário" } else { "Pronto" };
        if t.0 != s {
            t.0 = s.into();
        }
    }
    if (ready && loading.t >= MIN_S) || loading.t >= MAX_S {
        loading.on = false;
        loading.fading = Some(0.0);
        for (_, mut bg) in &mut segs {
            bg.0 = WHITE;
        }
    }
}

fn hide(mut commands: Commands, mut loading: ResMut<Loading>, screens: Query<Entity, With<Screen>>) {
    loading.on = false;
    loading.fading = None;
    for e in &screens {
        commands.entity(e).despawn();
    }
}
