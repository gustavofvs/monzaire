// The ink: outlines drawn from the depth buffer, in one pass over the picture, plus the final colour grade.
// Silhouettes where a neighbour is much farther away (the line lands on the nearer object), creases where the depth
// bends (a flat surface has an affine depth on screen, so its second difference is zero). Lines fade out in the
// distance, where a forest of fence posts and leaves would only turn into noise.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Ink {
    // near plane, line width in pixels, fade start (m), fade end (m)
    a: vec4<f32>,
    // line colour as a multiplier, strength
    color: vec4<f32>,
    // saturation, contrast, crease threshold, silhouette threshold
    grade: vec4<f32>,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var depth: texture_depth_2d;
@group(0) @binding(3) var<uniform> ink: Ink;

fn depth_at(p: vec2<i32>, hi: vec2<i32>) -> f32 {
    return textureLoad(depth, clamp(p, vec2<i32>(0), hi), 0);
}

// Distance along the view (reverse-z, infinite far plane: depth = near / z); the sky is very far
fn dist(d: f32) -> f32 {
    return ink.a.x / max(d, 1e-9);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let src = textureSample(screen, screen_sampler, in.uv);
    var c = src.rgb;

    // Grade: richer colour and a gentle S-curve, on the displayable range
    let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    c = max(mix(vec3<f32>(l), c, ink.grade.x), vec3<f32>(0.0));
    let s = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    c += (s * s * (3.0 - 2.0 * s) - s) * ink.grade.y;

    let size = vec2<i32>(textureDimensions(depth));
    let hi = size - vec2<i32>(1);
    let p = vec2<i32>(in.uv * vec2<f32>(size));
    let w = i32(ink.a.y);
    let d0 = depth_at(p, hi);
    if d0 <= 0.0 {
        return vec4<f32>(c, src.a);
    }
    let dl = depth_at(p + vec2<i32>(-w, 0), hi);
    let dr = depth_at(p + vec2<i32>(w, 0), hi);
    let du = depth_at(p + vec2<i32>(0, -w), hi);
    let dd = depth_at(p + vec2<i32>(0, w), hi);

    let z0 = dist(d0);
    // Silhouette: how much farther the farthest neighbour is, against this distance
    let zfar = max(max(dist(dl), dist(dr)), max(dist(du), dist(dd)));
    let sil = smoothstep(ink.grade.w, ink.grade.w * 2.0, (zfar - z0) / z0);
    // Crease: the depth's bend, against the depth itself (skipped across a silhouette, where it is meaningless)
    let bend = abs(dl + dr + du + dd - 4.0 * d0) / d0;
    let crease = smoothstep(ink.grade.z, ink.grade.z * 2.5, bend) * 0.75;

    let fade = 1.0 - smoothstep(ink.a.z, ink.a.w, z0);
    let e = max(sil, crease) * fade * ink.color.a;
    c = mix(c, c * ink.color.rgb, e);
    return vec4<f32>(c, src.a);
}
