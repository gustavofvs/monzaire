//! Dark Fantasy Racing HUD for the Rodovia ("Anel Expresso") mode:
//! - Top-center ornate winged speed & distance banner ("238 KM/H · 4,150 m")
//! - Top-left gothic filigree Combo / Near-Miss crest + live popup feed (no "Fim da Linha"!)
//! - Bottom-left live highway traffic radar mini-map + Dark Fantasy segmented telemetry bars (Chassi, Boost, Acel., Freio)
//! - Bottom-right WGSL Dark Fantasy obsidian & burnished-gold tachometer dial with giant speed & gear crest

use crate::menu::font;
use crate::rodovia::{Costura, Pop};
use crate::{CarState, Drive};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::ui_render::prelude::{MaterialNode, UiMaterial};

const OBSIDIAN: Color = Color::srgba(0.035, 0.042, 0.058, 0.86);
const OBSIDIAN_DEEP: Color = Color::srgba(0.022, 0.026, 0.038, 0.92);
const GOLD: Color = Color::srgb(0.84, 0.67, 0.38);
const GOLD_BRIGHT: Color = Color::srgb(0.98, 0.84, 0.52);
const GOLD_LINE: Color = Color::srgba(0.78, 0.62, 0.34, 0.55);
const IVORY: Color = Color::srgb(0.95, 0.92, 0.85);
const MIST: Color = Color::srgba(0.78, 0.80, 0.85, 0.78);
const EMBER: Color = Color::srgb(1.0, 0.24, 0.16);
const AMBER: Color = Color::srgb(1.0, 0.66, 0.18);
const BOOST_BLUE: Color = Color::srgb(0.24, 0.78, 1.0);
const EMERALD: Color = Color::srgb(0.24, 0.88, 0.58);

const RADAR_BLIPS: usize = 14;
const RADAR_W: f32 = 178.0;
const RADAR_H: f32 = 114.0;

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct DarkDialMaterial {
    #[uniform(0)]
    pub a: Vec4,
    #[uniform(0)]
    pub b: Vec4,
}

impl UiMaterial for DarkDialMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://monzaire/rodovia/dark_dial.wesl".into()
    }
}

#[derive(Component)]
pub struct CosturaHud;

#[derive(Component, Clone, Copy)]
pub enum HudTxt {
    TopSpeed,
    TopDist,
    Combo,
    ScoreSub,
    ValChassis,
    ValBoost,
    DialSpeed,
    DialGear,
    DialRpm,
    Popup(usize),
}

#[derive(Component, Clone, Copy)]
pub enum HudBar {
    Combo,
    Chassis,
    Boost,
    Throttle,
    Brake,
}

#[derive(Component)]
pub struct DamageBanner;

#[derive(Component)]
pub struct DialNode;

#[derive(Component)]
pub struct RadarCarDot(usize);

fn spawn_telemetry_row(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    bar: HudBar,
    val_txt: Option<HudTxt>,
    color: Color,
    initial_pct: f32,
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|r| {
            r.spawn((
                Text::new(label),
                font(10.5, FontWeight::BOLD),
                TextColor(MIST),
                Node { width: Val::Px(56.0), ..default() },
            ));
            r.spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(7.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.06)),
                BorderColor::all(Color::srgba(0.78, 0.62, 0.34, 0.32)),
            ))
            .with_children(|bg| {
                bg.spawn((
                    bar,
                    Node {
                        width: Val::Percent(initial_pct),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(color),
                ));
            });
            if let Some(vt) = val_txt {
                r.spawn((
                    vt,
                    Text::new("100%"),
                    font(10.5, FontWeight::BOLD),
                    TextColor(GOLD_BRIGHT),
                    Node { width: Val::Px(34.0), ..default() },
                ));
            } else {
                r.spawn(Node { width: Val::Px(34.0), ..default() });
            }
        });
}

#[allow(deprecated)]
pub fn spawn(commands: &mut Commands, dial_mats: &mut Assets<DarkDialMaterial>) {
    let dial_handle = dial_mats.add(DarkDialMaterial {
        a: Vec4::new(0.0, 1.0, 0.0, 0.0),
        b: Vec4::new(0.78, 0.0, 0.0, 0.94),
    });

    commands
        .spawn((
            CosturaHud,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .with_children(|root| {
            // 1. TOP-CENTER: Ornate Dark Fantasy Speed & Distance Wing Banner
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(16.0),
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(-135.0)),
                    width: Val::Px(270.0),
                    padding: UiRect::axes(Val::Px(20.0), Val::Px(8.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(1.0),
                    border: UiRect::vertical(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(OBSIDIAN),
                BorderColor::all(GOLD_LINE),
            ))
            .with_children(|top| {
                top.spawn((HudTxt::TopSpeed, Text::new("0 KM/H"), font(34.0, FontWeight::BOLD), TextColor(IVORY)));
                top.spawn((HudTxt::TopDist, Text::new("0 m  ·  RECORDE 0"), font(12.0, FontWeight::SEMIBOLD), TextColor(GOLD)));
            });

            // 2. TOP-LEFT: Gothic Filigree Combo & Near-Miss Crest + Live Event Feed
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(18.0),
                left: Val::Px(22.0),
                width: Val::Px(300.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|tl| {
                tl.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(11.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(OBSIDIAN),
                    BorderColor::all(GOLD_LINE),
                ))
                .with_children(|card| {
                    card.spawn((HudTxt::Combo, Text::new("RODOVIA ETERNA"), font(22.0, FontWeight::BOLD), TextColor(GOLD_BRIGHT)));
                    card.spawn((HudTxt::ScoreSub, Text::new("PONTOS 0  ·  MAX 0 km/h"), font(12.0, FontWeight::SEMIBOLD), TextColor(MIST)));
                    card.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(4.0),
                            margin: UiRect::top(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08)),
                    ))
                    .with_children(|bg| {
                        bg.spawn((
                            HudBar::Combo,
                            Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() },
                            BackgroundColor(GOLD_BRIGHT),
                        ));
                    });
                });

                // Live Near-Miss / Event pop-ups right below the crest
                tl.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    padding: UiRect::left(Val::Px(4.0)),
                    ..default()
                })
                .with_children(|feed| {
                    for i in 0..4 {
                        feed.spawn((HudTxt::Popup(i), Text::new(""), font(17.0, FontWeight::BOLD), TextColor(AMBER)));
                    }
                });
            });

            // 3. TOP-CENTER DAMAGE REPAIR HINT (only visible when heavily damaged — NEVER stops the car!)
            root.spawn((
                DamageBanner,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(92.0),
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(-180.0)),
                    width: Val::Px(360.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.24, 0.03, 0.02, 0.88)),
                BorderColor::all(EMBER),
                Visibility::Hidden,
            ))
            .with_children(|b| {
                b.spawn((Text::new("CARRO DANIFICADO  ·  APERTE R PARA REPARAR"), font(12.5, FontWeight::BOLD), TextColor(IVORY)));
            });

            // 4. BOTTOM-LEFT: Live Highway Traffic Radar Mini-Map + Dark Fantasy Telemetry Bars
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(22.0),
                left: Val::Px(22.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|bl| {
                // Live Highway Radar Box
                bl.spawn((
                    Node {
                        width: Val::Px(RADAR_W),
                        height: Val::Px(RADAR_H),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(OBSIDIAN_DEEP),
                    BorderColor::all(GOLD_LINE),
                ))
                .with_children(|r| {
                    for lane_x in [0.16, 0.33, 0.50, 0.67, 0.84] {
                        let is_med = (lane_x - 0.50_f32).abs() < 0.02;
                        r.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(lane_x * 100.0),
                                top: Val::Px(0.0),
                                width: Val::Px(if is_med { 1.5 } else { 1.0 }),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(if is_med { Color::srgba(0.95, 0.72, 0.18, 0.36) } else { Color::srgba(1.0, 1.0, 1.0, 0.10) }),
                        ));
                    }
                    r.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(RADAR_W * 0.5 - 5.0),
                            top: Val::Px(RADAR_H * 0.74 - 7.0),
                            width: Val::Px(10.0),
                            height: Val::Px(15.0),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(BOOST_BLUE),
                    ));
                    for i in 0..RADAR_BLIPS {
                        r.spawn((
                            RadarCarDot(i),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(-20.0),
                                top: Val::Px(-20.0),
                                width: Val::Px(7.0),
                                height: Val::Px(13.0),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(EMBER),
                            Visibility::Hidden,
                        ));
                    }
                });

                // Compact Dark Fantasy Segmented Telemetry Panel
                bl.spawn((
                    Node {
                        width: Val::Px(220.0),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(OBSIDIAN),
                    BorderColor::all(GOLD_LINE),
                ))
                .with_children(|tel| {
                    spawn_telemetry_row(tel, "CHASSI", HudBar::Chassis, Some(HudTxt::ValChassis), EMERALD, 100.0);
                    spawn_telemetry_row(tel, "BOOST", HudBar::Boost, Some(HudTxt::ValBoost), BOOST_BLUE, 100.0);
                    spawn_telemetry_row(tel, "ACEL.", HudBar::Throttle, None, GOLD_BRIGHT, 0.0);
                    spawn_telemetry_row(tel, "FREIO", HudBar::Brake, None, EMBER, 0.0);
                });
            });

            // 5. BOTTOM-RIGHT: Ornate Dark Fantasy WGSL Tachometer + Speed + Gear Crest
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(14.0),
                right: Val::Px(20.0),
                width: Val::Px(248.0),
                height: Val::Px(248.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|br| {
                br.spawn((
                    DialNode,
                    MaterialNode(dial_handle),
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(248.0),
                        height: Val::Px(248.0),
                        ..default()
                    },
                ));
                br.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                })
                .with_children(|mid| {
                    mid.spawn((HudTxt::DialSpeed, Text::new("0"), font(44.0, FontWeight::BOLD), TextColor(IVORY)));
                    mid.spawn((HudTxt::DialRpm, Text::new("KM/H"), font(11.0, FontWeight::BOLD), TextColor(GOLD)));
                });
                br.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(32.0),
                        width: Val::Px(36.0),
                        height: Val::Px(36.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(OBSIDIAN_DEEP),
                    BorderColor::all(GOLD),
                ))
                .with_children(|g| {
                    g.spawn((HudTxt::DialGear, Text::new("1"), font(22.0, FontWeight::BOLD), TextColor(GOLD_BRIGHT)));
                });
            });
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    co: Res<Costura>,
    car: Res<CarState>,
    drive: Res<Drive>,
    mut dial_mats: ResMut<Assets<DarkDialMaterial>>,
    dial_q: Query<&MaterialNode<DarkDialMaterial>, With<DialNode>>,
    mut txt_q: Query<(&HudTxt, &mut Text, &mut TextColor)>,
    mut bar_q: Query<(&HudBar, &mut Node, &mut BackgroundColor), Without<RadarCarDot>>,
    mut dmg_banner: Query<&mut Visibility, (With<DamageBanner>, Without<RadarCarDot>, Without<crate::HelpText>)>,
    mut help_q: Query<&mut Visibility, (With<crate::HelpText>, Without<DamageBanner>, Without<RadarCarDot>)>,
    mut radar_q: Query<(&RadarCarDot, &mut Node, &mut Visibility), (Without<DamageBanner>, Without<HudBar>, Without<crate::HelpText>)>,
) {
    for mut v in &mut help_q {
        if *v != Visibility::Hidden {
            *v = Visibility::Hidden;
        }
    }
    let f = &drive.frame;
    let kmh = (f.speed_ms * 3.6).max(0.0);
    let max_rpm = f.limiter_rpm.max(7200.0);
    let rpm_norm = (f.rpm / max_rpm).clamp(0.0, 1.0);
    let integrity = (1.0 - co.damage).clamp(0.0, 1.0);
    let boost_pct = if f.ers_pct > 0.01 { (f.ers_pct / 100.0).clamp(0.0, 1.0) } else if f.boost { 1.0 } else { (0.62 + 0.38 * rpm_norm).clamp(0.0, 1.0) };

    // Update WGSL Dark Fantasy Dial uniforms
    if let Ok(mat_node) = dial_q.single() {
        if let Some(mut m) = dial_mats.get_mut(&mat_node.0) {
            m.a = Vec4::new(rpm_norm, boost_pct, f.throttle.clamp(0.0, 1.0), co.damage);
            m.b = Vec4::new(0.78, if f.rpm > max_rpm * 0.92 { 1.0 } else { 0.0 }, (kmh / 320.0).clamp(0.0, 1.0), 0.94);
        }
    }

    for (kind, mut t, mut c) in &mut txt_q {
        match *kind {
            HudTxt::TopSpeed => t.0 = format!("{:.0} KM/H", kmh),
            HudTxt::TopDist => t.0 = format!("{} m  ·  RECORDE {}", co.score.distance as u64, co.best.score),
            HudTxt::Combo => {
                if co.score.combo > 0 {
                    t.0 = format!("COMBO x{}  ({:.1}x)", co.score.combo, co.score.mult());
                    c.0 = GOLD_BRIGHT;
                } else {
                    t.0 = format!("PONTOS {}", co.score.total());
                    c.0 = IVORY;
                }
            }
            HudTxt::ScoreSub => {
                t.0 = format!("RASPÕES {}  ·  MAX {:.0} km/h  ·  LIMPO {:.1} km", co.score.raspoes, co.score.top_kmh, co.score.clean / 1000.0);
            }
            HudTxt::ValChassis => t.0 = format!("{:.0}%", integrity * 100.0),
            HudTxt::ValBoost => t.0 = format!("{:.0}%", boost_pct * 100.0),
            HudTxt::DialSpeed => t.0 = format!("{:.0}", kmh),
            HudTxt::DialRpm => t.0 = format!("KM/H  ·  {:.0} RPM", f.rpm),
            HudTxt::DialGear => {
                t.0 = match f.gear {
                    -1 => "R".into(),
                    0 => "N".into(),
                    g => g.to_string(),
                };
            }
            HudTxt::Popup(slot) => {
                if let Some((pop, age)) = co.pops.iter().rev().nth(slot) {
                    let alpha = ((2.0 - age) / 0.65).clamp(0.0, 1.0);
                    let (msg, col) = match pop {
                        Pop::Raspao { points, close, oncoming } => {
                            let tag = match (close, oncoming) {
                                (true, true) => "RASPÃO INSANO CONTRAMÃO!",
                                (true, false) => "RASPÃO PERFEITO!",
                                (false, true) => "CONTRAMÃO!",
                                (false, false) => "RASPÃO!",
                            };
                            (format!("+{points}  {tag}"), if *close || *oncoming { GOLD_BRIGHT } else { AMBER })
                        }
                        Pop::Crash => ("IMPACTO!  COMBO QUEBRADO".into(), EMBER),
                        Pop::Scrape => ("RALOU NA LATERAL!".into(), AMBER),
                        Pop::CleanKm(pts) => (format!("+{pts}  KM LIMPO"), EMERALD),
                        Pop::ComboBanked(pts) => (format!("+{pts}  COMBO SALVO"), GOLD_BRIGHT),
                    };
                    t.0 = msg;
                    c.0 = col.with_alpha(alpha);
                } else {
                    t.0.clear();
                }
            }
        }
    }

    for (bar, mut node, mut bg) in &mut bar_q {
        match *bar {
            HudBar::Combo => node.width = Val::Percent((co.score.combo_t / 4.8).clamp(0.0, 1.0) * 100.0),
            HudBar::Chassis => {
                node.width = Val::Percent(integrity * 100.0);
                bg.0 = if integrity > 0.6 { EMERALD } else if integrity > 0.3 { AMBER } else { EMBER };
            }
            HudBar::Boost => node.width = Val::Percent(boost_pct * 100.0),
            HudBar::Throttle => node.width = Val::Percent(f.throttle.clamp(0.0, 1.0) * 100.0),
            HudBar::Brake => node.width = Val::Percent(f.brake.clamp(0.0, 1.0) * 100.0),
        }
    }

    if let Ok(mut v) = dmg_banner.single_mut() {
        *v = if co.damage > 0.55 { Visibility::Inherited } else { Visibility::Hidden };
    }

    // Update live bottom-left highway traffic radar blips
    let inv_rot = car.rotation.inverse();
    let mut nearby: Vec<(f32, f32)> = co
        .cars
        .iter()
        .filter_map(|c| {
            let rel = inv_rot * (c.pos - car.position);
            if rel.z > -32.0 && rel.z < 115.0 && rel.x.abs() < 24.0 {
                Some((-rel.x, rel.z))
            } else {
                None
            }
        })
        .collect();
    nearby.sort_by(|a, b| (a.0 * a.0 + a.1 * a.1).partial_cmp(&(b.0 * b.0 + b.1 * b.1)).unwrap_or(std::cmp::Ordering::Equal));

    for (dot, mut node, mut vis) in &mut radar_q {
        if let Some(&(rx, rz)) = nearby.get(dot.0) {
            let sx = RADAR_W * 0.5 + (rx / 24.0) * (RADAR_W * 0.46) - 3.5;
            let sy = RADAR_H * 0.74 - (rz / 115.0) * (RADAR_H * 0.70) - 6.5;
            node.left = Val::Px(sx.clamp(2.0, RADAR_W - 9.0));
            node.top = Val::Px(sy.clamp(2.0, RADAR_H - 15.0));
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}
