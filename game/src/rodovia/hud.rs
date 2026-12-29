//! HUD overlay for the Rodovia / Costura mode: score, combo meter, "linha" thread bar, live event pop-ups,
//! compact stats card and the end-of-run result overlay.

use crate::menu::font;
use crate::rodovia::{Costura, Pop};
use bevy::prelude::*;

const VOLT: Color = Color::srgb(0.80, 1.0, 0.0);
const AMBER: Color = Color::srgb(1.0, 0.68, 0.12);
const RED: Color = Color::srgb(1.0, 0.22, 0.22);
const TEXT: Color = Color::srgb(0.97, 0.98, 1.0);
const SUB: Color = Color::srgba(0.88, 0.91, 0.96, 0.72);
const GLASS: Color = Color::srgba(0.03, 0.04, 0.06, 0.78);

#[derive(Component)]
pub struct CosturaHud;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct ComboText;

#[derive(Component)]
pub struct ComboBar;

#[derive(Component)]
pub struct LinhaBar;

#[derive(Component)]
pub struct StatsText;

#[derive(Component)]
pub struct PopupSlot(usize);

#[derive(Component)]
pub struct ResultOverlay;

#[derive(Component)]
pub struct ResultStats;

#[derive(Component)]
pub struct ResultBadge;

#[allow(deprecated)]
pub fn spawn(commands: &mut Commands) {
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
            // Top-center score + combo + linha bar
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(18.0),
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(-180.0)),
                    width: Val::Px(360.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    border: UiRect::top(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor::all(VOLT),
            ))
            .with_children(|p| {
                p.spawn((ScoreText, Text::new("0"), font(36.0, FontWeight::BOLD), TextColor(TEXT)));
                p.spawn((ComboText, Text::new(""), font(14.0, FontWeight::BOLD), TextColor(VOLT)));
                // Combo decay bar
                p.spawn((Node { width: Val::Percent(100.0), height: Val::Px(4.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)))).with_children(|bg| {
                    bg.spawn((ComboBar, Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(VOLT)));
                });
                // Linha thread bar
                p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(8.0), margin: UiRect::top(Val::Px(2.0)), ..default() }).with_children(|r| {
                    r.spawn((Text::new("LINHA"), font(11.0, FontWeight::BOLD), TextColor(SUB)));
                    r.spawn((Node { flex_grow: 1.0, height: Val::Px(7.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)))).with_children(|bg| {
                        bg.spawn((LinhaBar, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(VOLT)));
                    });
                });
            });

            // Top-left compact stats card (below the mode badge so it never overlaps the lap panel)
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(74.0),
                    left: Val::Px(22.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    border: UiRect::left(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor::all(VOLT),
            ))
            .with_children(|p| {
                p.spawn((StatsText, Text::new(""), font(13.0, FontWeight::SEMIBOLD), TextColor(SUB)));
            });

            // Pop-up feed under the score panel
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(132.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-220.0)),
                width: Val::Px(440.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(3.0),
                ..default()
            })
            .with_children(|feed| {
                for i in 0..5 {
                    feed.spawn((PopupSlot(i), Text::new(""), font(20.0, FontWeight::BOLD), TextColor(VOLT)));
                }
            });

            // End-of-run result card (hidden until `co.ended`)
            root.spawn((
                ResultOverlay,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.01, 0.015, 0.025, 0.72)),
                Visibility::Hidden,
            ))
            .with_children(|ov| {
                ov.spawn((
                    Node {
                        width: Val::Px(460.0),
                        padding: UiRect::all(Val::Px(28.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.94)),
                    BorderColor::all(VOLT),
                ))
                .with_children(|card| {
                    card.spawn((Text::new("FIM DA LINHA"), font(42.0, FontWeight::BOLD), TextColor(TEXT)));
                    card.spawn((ResultBadge, Text::new(""), font(18.0, FontWeight::BOLD), TextColor(VOLT)));
                    card.spawn((ResultStats, Text::new(""), font(16.0, FontWeight::MEDIUM), TextColor(SUB), TextLayout::justify(Justify::Center)));
                    card.spawn((Text::new("ENTER / X CORRER DE NOVO   ·   ESC PAUSA"), font(13.0, FontWeight::BOLD), TextColor(VOLT)));
                });
            });
        });
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    co: Res<Costura>,
    mut score_q: Query<&mut Text, (With<ScoreText>, Without<ComboText>, Without<StatsText>, Without<PopupSlot>, Without<ResultStats>, Without<ResultBadge>)>,
    mut combo_q: Query<(&mut Text, &mut TextColor), (With<ComboText>, Without<ScoreText>, Without<StatsText>, Without<PopupSlot>, Without<ResultStats>, Without<ResultBadge>)>,
    mut combo_bar: Query<&mut Node, (With<ComboBar>, Without<LinhaBar>)>,
    mut linha_bar: Query<(&mut Node, &mut BackgroundColor), (With<LinhaBar>, Without<ComboBar>)>,
    mut stats_q: Query<&mut Text, (With<StatsText>, Without<ScoreText>, Without<ComboText>, Without<PopupSlot>, Without<ResultStats>, Without<ResultBadge>)>,
    mut pops_q: Query<(&PopupSlot, &mut Text, &mut TextColor), (Without<ScoreText>, Without<ComboText>, Without<StatsText>, Without<ResultStats>, Without<ResultBadge>)>,
    mut res_vis: Query<&mut Visibility, With<ResultOverlay>>,
    mut res_badge: Query<&mut Text, (With<ResultBadge>, Without<ScoreText>, Without<ComboText>, Without<StatsText>, Without<PopupSlot>, Without<ResultStats>)>,
    mut res_stats: Query<&mut Text, (With<ResultStats>, Without<ScoreText>, Without<ComboText>, Without<StatsText>, Without<PopupSlot>, Without<ResultBadge>)>,
) {
    if let Ok(mut t) = score_q.single_mut() {
        t.0 = format!("{}", co.score.total());
    }
    if let Ok((mut t, mut c)) = combo_q.single_mut() {
        if co.score.combo > 0 {
            t.0 = format!("x{:.2}  ·  {} RASPÕES  (+{:.0})", co.score.mult(), co.score.combo, co.score.chain);
            c.0 = VOLT;
        } else {
            t.0 = format!("RECORDE {}", co.best.score);
            c.0 = SUB;
        }
    }
    if let Ok(mut n) = combo_bar.single_mut() {
        n.width = Val::Percent((co.score.combo_t / 4.5).clamp(0.0, 1.0) * 100.0);
    }
    if let Ok((mut n, mut bg)) = linha_bar.single_mut() {
        n.width = Val::Percent((co.linha * 100.0).clamp(0.0, 100.0));
        bg.0 = if co.linha > 0.45 {
            VOLT
        } else if co.linha > 0.22 {
            AMBER
        } else {
            RED
        };
    }
    if let Ok(mut t) = stats_q.single_mut() {
        t.0 = format!(
            "MAX {:.0} km/h\nLIMPO {:.2} km\nRASPÕES {}",
            co.score.top_kmh,
            co.score.clean / 1000.0,
            co.score.raspoes
        );
    }
    for (slot, mut t, mut c) in &mut pops_q {
        if let Some((pop, age)) = co.pops.iter().rev().nth(slot.0) {
            let alpha = ((1.8 - age) / 0.6).clamp(0.0, 1.0);
            let (msg, col) = match pop {
                Pop::Raspao { points, close, oncoming } => {
                    let tag = match (close, oncoming) {
                        (true, true) => "RASPÃO INSANO CONTRAMÃO",
                        (true, false) => "RASPÃO FINO",
                        (false, true) => "CONTRAMÃO",
                        (false, false) => "RASPÃO",
                    };
                    (format!("{tag}  +{points}"), if *oncoming || *close { VOLT } else { TEXT })
                }
                Pop::Crash => ("BATIDA!  COMBO PERDIDO".into(), RED),
                Pop::Scrape => ("RALOU!".into(), AMBER),
                Pop::CleanKm(pts) => (format!("KM LIMPO  +{pts}"), Color::srgb(0.3, 0.92, 0.6)),
                Pop::ComboBanked(pts) => (format!("COMBO SALVO  +{pts}"), VOLT),
            };
            t.0 = msg;
            c.0 = col.with_alpha(alpha);
        } else {
            t.0.clear();
        }
    }
    if let Ok(mut v) = res_vis.single_mut() {
        *v = if co.ended { Visibility::Inherited } else { Visibility::Hidden };
    }
    if co.ended {
        if let Ok(mut b) = res_badge.single_mut() {
            b.0 = if co.new_record { "NOVO RECORDE!".into() } else { format!("Recorde anterior: {}", co.best.score) };
        }
        if let Ok(mut s) = res_stats.single_mut() {
            s.0 = format!(
                "Pontuação: {}\nMelhor combo: {}  ·  Raspões: {}\nDistância limpa: {:.2} km  ·  Vel. máx: {:.0} km/h\nRecorde da pista: {}",
                co.score.total(),
                co.score.best_combo,
                co.score.raspoes,
                co.score.best_clean / 1000.0,
                co.score.top_kmh,
                co.best.score.max(co.score.total()),
            );
        }
    }
}
