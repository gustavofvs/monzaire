// The backdrop's motion: streaks of light rushing past on a slant, as from a fast car, with the window darkened on
// the left and along the bottom so the type reads over the scene
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import bevy_render::globals::Globals;

struct Streaks {
    // streaks' strength, left shade, bottom shade, speed
    a: vec4<f32>,
}

@group(0) @binding(1)
var<uniform> globals: Globals;
@group(1) @binding(0)
var<uniform> s: Streaks;

const VOLT: vec3<f32> = vec3<f32>(0.80, 1.0, 0.0);

fn hash(x: f32) -> f32 {
    return fract(sin(x * 91.3458) * 47453.5453);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let aspect = in.size.x / max(in.size.y, 1.0);
    let uv = in.uv;
    // Shade for the type: from the left and from the bottom
    let left = s.a.y * (1.0 - smoothstep(0.0, 0.55, uv.x));
    let bottom = s.a.z * smoothstep(0.62, 1.0, uv.y);
    let top = 0.35 * s.a.z * (1.0 - smoothstep(0.0, 0.18, uv.y));
    let shade = clamp(left + bottom + top, 0.0, 0.92);
    // Streaks: thin rows on a slant, each with its own speed and length
    let q = vec2<f32>(uv.x * aspect + uv.y * 0.22, uv.y);
    let row = floor(q.y * 140.0);
    let h = hash(row);
    var light = 0.0;
    var tint = vec3<f32>(1.0);
    if h > 0.78 {
        let speed = (0.6 + 1.8 * hash(row + 3.1)) * s.a.w;
        let len = 0.08 + 0.35 * hash(row + 9.7);
        let x = fract(q.x * 0.35 + globals.time * speed * 0.18 + hash(row + 1.3));
        let head = smoothstep(len, 0.0, x) * step(0.0, x);
        let across = 1.0 - abs(fract(q.y * 140.0) - 0.5) * 2.0;
        light = head * head * smoothstep(0.2, 0.9, across) * s.a.x;
        // Stronger on the right, where the car is not
        light = light * (0.35 + 0.65 * smoothstep(0.25, 1.0, uv.x));
        if hash(row + 5.5) > 0.7 {
            tint = VOLT;
        }
    }
    let a = shade + light * (1.0 - shade);
    let rgb = (tint * light) / max(a, 0.001);
    return vec4<f32>(rgb, a);
}
