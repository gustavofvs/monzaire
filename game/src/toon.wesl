// Monzaire's stylised surface: the material's own colour and textures, lit in flat bands instead of by PBR.
// A sunlit band and a narrower brighter one, cool-tinted shade under a sky/ground hemisphere, the sun's shadow cut
// clean, a hard highlight on glossy paint and a rim of sky light round the car's edges. No environment map, no
// clustered lights loop: one light, one shadow lookup.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    mesh_view_bindings::{view, lights},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    shadows::fetch_directional_shadow,
    forward_io::{VertexOutput, FragmentOutput},
};

@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// Light in the picture's own terms (1 is the full colour of a surface)
const SKY_AMBIENT: vec3<f32> = vec3<f32>(0.54, 0.60, 0.78);
const GROUND_AMBIENT: vec3<f32> = vec3<f32>(0.42, 0.39, 0.40);
const SUN: vec3<f32> = vec3<f32>(0.66, 0.56, 0.38);
const RIM: vec3<f32> = vec3<f32>(0.70, 0.82, 1.0);

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

@fragment
fn fragment(vertex_output: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = vertex_output;

@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material.flags, pbr_input.material.alpha_cutoff, pbr_input.material.base_color);

    var out: FragmentOutput;
    let base = pbr_input.material.base_color;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u {
        out.color = base;
        out.color = main_pass_post_lighting_processing(pbr_input, out.color);
        return out;
    }

    // Flatter, richer colour: a little more saturation, metal read as its tint
    var albedo = base.rgb;
    albedo = mix(vec3<f32>(luma(albedo)), albedo, 1.2);
    let metal = pbr_input.material.metallic;
    albedo = mix(albedo, albedo * 0.85 + 0.06, metal);

    let N = pbr_input.N;
    let V = pbr_input.V;
    let light = &lights.directional_lights[0];
    let L = (*light).direction_to_light;
    let ndl = dot(N, L);

    var shadow = 1.0;
    if ((pbr_input.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u && ((*light).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u && ndl > -0.05) {
        let view_z = dot(vec4<f32>(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), pbr_input.world_position);
        shadow = fetch_directional_shadow(0u, pbr_input.world_position, pbr_input.world_normal, view_z, pbr_input.frag_coord.xy);
    }
    let lit_mask = smoothstep(0.35, 0.65, shadow);

    // Two bands of sun: the lit side, and a brighter core facing it
    let band = (0.72 * smoothstep(0.0, 0.06, ndl) + 0.28 * smoothstep(0.42, 0.48, ndl)) * lit_mask;
    let hemi = mix(GROUND_AMBIENT, SKY_AMBIENT, N.y * 0.5 + 0.5);
    // A fill independent of the colour: blacks lift to a cool dark grey instead of a void (cockpits, tyres)
    var c = albedo * (hemi + SUN * band) + hemi * 0.035;

    // Glossy surfaces (paint, carbon, visors): one hard highlight, and sky light round the edges
    let gloss = clamp(1.0 - pbr_input.material.perceptual_roughness, 0.0, 1.0);
    if gloss > 0.4 {
        let H = normalize(L + V);
        let ndh = max(dot(N, H), 0.0);
        let edge = mix(0.94, 0.993, gloss);
        let spec = smoothstep(edge, edge + 0.004, ndh) * band;
        c += vec3<f32>(1.0, 0.96, 0.88) * spec * (0.35 + 0.5 * gloss);
        let ndv = max(dot(N, V), 0.0);
        let rim = smoothstep(0.66, 0.74, 1.0 - ndv) * (1.0 - smoothstep(0.55, 0.85, N.y));
        c += RIM * rim * (0.08 + 0.18 * gloss) * (0.5 + 0.5 * luma(albedo));
    }

    // Lamps, screens, glowing buttons
    let e = pbr_input.material.emissive;
    c += e.rgb * mix(1.0, view.exposure, e.a);

    out.color = vec4<f32>(c, base.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
