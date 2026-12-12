//! An imported circuit (`tools/import_track.mjs`, kept in your user data folder): its GLB drawn as the world, its
//! physics colliders hidden. The physics process loads the same folder (`MONZAIRE_TRACK`).

use bevy::asset::io::AssetSourceBuilder;
use bevy::gltf::GltfExtras;
use bevy::prelude::*;
use std::path::PathBuf;

pub fn tracks_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join("Library/Application Support/Monzaire/tracks")
}

/// The circuit to drive: `MONZAIRE_TRACK=<id>` (an imported one) or `rise` (the built-in RISE Motordrome); by
/// default Sebring when it is imported
pub fn chosen() -> Option<PathBuf> {
    let id = std::env::var("MONZAIRE_TRACK").unwrap_or_else(|_| "sebring".into());
    if id.is_empty() || id == "rise" {
        return None;
    }
    let dir = tracks_dir().join(&id);
    dir.join("track_data.json").exists().then_some(dir)
}

#[derive(Resource, Clone)]
pub struct TrackModel {
    pub id: String,
}

#[derive(Resource, Default)]
pub struct Prepared(bool);

#[derive(Component)]
pub struct TrackRoot;

pub fn register_source(app: &mut App) {
    let dir = tracks_dir();
    let _ = std::fs::create_dir_all(&dir);
    app.register_asset_source("tracks", AssetSourceBuilder::platform_default(&dir.to_string_lossy(), None));
}

pub fn spawn(commands: &mut Commands, assets: &AssetServer, model: &TrackModel) {
    let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("tracks://{}/track.glb", model.id)));
    commands.spawn((TrackRoot, WorldAssetRoot(scene), Transform::default()));
}

/// Once the scene is in: hide what is only physics (colliders, surface patches, nodes marked hidden or collider)
pub fn prepare(mut commands: Commands, mut done: ResMut<Prepared>, nodes: Query<(Entity, &Name, Option<&GltfExtras>)>) {
    if done.0 || !nodes.iter().any(|(_, n, _)| n.as_str().starts_with("Track_Collider_")) {
        return;
    }
    done.0 = true;
    let mut hidden = 0;
    for (e, name, extras) in &nodes {
        let n = name.as_str();
        let marked = extras.is_some_and(|x| {
            serde_json::from_str::<serde_json::Value>(&x.value)
                .map(|v| v["hidden"].as_bool() == Some(true) || v["collider"].is_string())
                .unwrap_or(false)
        });
        if n.starts_with("Track_Collider_") || n.starts_with("Track_Surface_") || marked {
            commands.entity(e).insert(Visibility::Hidden);
            hidden += 1;
        }
    }
    eprintln!("Monzaire: circuit model in, {hidden} physics nodes hidden");
}
