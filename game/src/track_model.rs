//! An imported circuit (`tools/import_track.mjs`, kept in your user data folder): its GLB drawn as the world, its
//! physics colliders hidden. The physics process loads the same folder (`MONZAIRE_TRACK`).

use bevy::asset::io::AssetSourceBuilder;
use bevy::gltf::GltfExtras;
use bevy::prelude::*;
use std::path::PathBuf;

pub fn tracks_dir() -> PathBuf {
    crate::paths::user_tracks_dir()
}

/// The circuit to drive: `MONZAIRE_TRACK=<id>` (user imported first, then bundled `data/tracks/<id>`) or `rise`
pub fn dir_for(id: &str) -> Option<PathBuf> {
    crate::paths::find_track_dir(id)
}

#[derive(Resource, Clone)]
pub struct TrackModel {
    pub id: String,
}

#[derive(Resource, Default)]
pub struct Prepared(pub bool);

#[derive(Component)]
pub struct TrackRoot;

pub fn register_source(app: &mut App) {
    let dir = tracks_dir();
    let _ = std::fs::create_dir_all(&dir);
    app.register_asset_source("tracks", AssetSourceBuilder::platform_default(&dir.to_string_lossy(), None));
    if let Some(bundled) = crate::paths::bundled_tracks_dir() {
        app.register_asset_source("bundled-tracks", AssetSourceBuilder::platform_default(&bundled.to_string_lossy(), None));
    }
}

pub fn spawn(commands: &mut Commands, assets: &AssetServer, model: &TrackModel) {
    // A circuit with no model (a procedural one, such as the Rodovia mode's highway) is drawn by its own code
    let Some((_, source)) = crate::paths::find_track_model_source(&model.id) else {
        return;
    };
    let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("{source}://{}/track.glb", model.id)));
    commands.spawn((crate::SessionEntity, TrackRoot, WorldAssetRoot(scene), Transform::default()));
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

/// Draw budget for the circuit's model. A converted circuit is hundreds of meshes and millions of triangles, and
/// every shadow cascade and prepass draws them again. Small things are not drawn far away, and flat or tiny things
/// cast no shadow (the ground has nothing under it to shade; a cone's shadow is a few pixels)
#[allow(clippy::type_complexity)]
pub fn budget(mut commands: Commands, meshes: Query<(Entity, &bevy::camera::primitives::Aabb, &GlobalTransform), Added<bevy::camera::primitives::Aabb>>, parents: Query<&ChildOf>, roots: Query<(), With<TrackRoot>>, mut counted: Local<usize>) {
    for (e, aabb, gt) in &meshes {
        if !parents.iter_ancestors(e).any(|a| roots.contains(a)) {
            continue;
        }
        let half = Vec3::from(aabb.half_extents) * gt.scale().abs();
        let size = half.length() * 2.0;
        let height = half.y * 2.0;
        let flat = height < 0.6 && size > 6.0;
        let mut c = commands.entity(e);
        if size < 4.0 || flat {
            c.insert(bevy::light::NotShadowCaster);
        }
        let far = match size {
            s if s < 2.0 => Some(130.0),
            s if s < 8.0 => Some(320.0),
            s if s < 30.0 => Some(750.0),
            _ => None,
        };
        if let Some(d) = far {
            c.insert(bevy::camera::visibility::VisibilityRange { start_margin: 0.0..0.0, end_margin: d..d * 1.1, use_aabb: true });
        }
        *counted += 1;
        if *counted % 100 == 0 {
            eprintln!("Monzaire: draw budget on {} circuit meshes", *counted);
        }
    }
}
