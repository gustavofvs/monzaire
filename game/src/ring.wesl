// A tyre-life ring (ported from LibreCorsa's F1-Like HUD, AGPL-3.0): a dark disc, a faint full track, the life left
// as an arc from twelve o'clock, clockwise
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Ring {
    // life left (0..1), dashed (punctured: 0/1)
    a: vec4<f32>,
    color: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> ring: Ring;

const CHALK: vec3<f32> = vec3<f32>(0.913, 0.933, 0.955);
const VOID: vec3<f32> = vec3<f32>(0.0025, 0.0028, 0.004);

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    // In units of a 50 × 50 box: radius 22, stroke 3.5
    let p = (in.uv - vec2<f32>(0.5)) * 50.0;
    let aa = 50.0 / max(in.size.x, 1.0);
    let d = length(p);
    let disc = clamp(0.5 - (d - 23.75) / aa, 0.0, 1.0);
    let band = clamp(0.5 - (abs(d - 22.0) - 1.75) / aa, 0.0, 1.0);
    let ang = degrees(atan2(p.x, -p.y));
    let a360 = select(ang, ang + 360.0, ang < 0.0);
    let lit = select(0.0, 1.0, a360 <= ring.a.x * 360.0);
    var rgb = VOID;
    var a = disc * 0.72;
    let track = band * 0.12;
    rgb = mix(rgb, CHALK, track / max(a + track * (1.0 - a), 0.0001));
    a = a + track * (1.0 - a);
    let on = band * lit;
    rgb = mix(rgb, ring.color.rgb, on);
    a = a + on * (1.0 - a);
    return vec4<f32>(rgb, a);
}
