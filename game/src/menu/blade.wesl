// A blade: the menu's slanted shape. A parallelogram leaning forward, a fine carbon weave, an accent bar on its
// left edge, a hairline of light along its top; focused, it fills with the hot colour and a sheen runs across it
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import bevy_render::globals::Globals;

struct Blade {
    fill: vec4<f32>,
    hot: vec4<f32>,
    // slant (px across the whole height), focus (0..1), accent bar width (px), seed
    a: vec4<f32>,
    // weave strength, top edge light, sheen, _
    b: vec4<f32>,
}

@group(0) @binding(1)
var<uniform> globals: Globals;
@group(1) @binding(0)
var<uniform> m: Blade;

const DARK: vec3<f32> = vec3<f32>(0.02, 0.025, 0.035);

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * in.size;
    let s = m.a.x;
    // Leaning forward: the top is shifted right
    let x0 = s * (1.0 - in.uv.y);
    let x1 = in.size.x - s * in.uv.y;
    let inside = min(p.x - x0, x1 - p.x);
    let cov = clamp(inside + 0.5, 0.0, 1.0) * clamp(min(p.y, in.size.y - p.y) + 0.5, 0.0, 1.0);
    if cov <= 0.0 {
        return vec4<f32>(0.0);
    }
    let f = m.a.y;
    var c = mix(m.fill, m.hot, f);
    // The weave: fine diagonal threads, fading out as the blade lights up
    let w = fract((p.x + p.y) / 4.0);
    c = vec4<f32>(c.rgb + vec3<f32>(select(-1.0, 1.0, w < 0.5) * m.b.x * (1.0 - f)), c.a);
    // The accent on the left edge: the hot colour, dark once the blade is lit
    let along = p.x - x0;
    if along < m.a.z {
        c = vec4<f32>(mix(m.hot.rgb, DARK, f), max(c.a, 1.0));
    }
    // Light along the top edge
    if p.y < 1.5 {
        c = vec4<f32>(mix(c.rgb, vec3<f32>(1.0), m.b.y * (1.0 - f * 0.5)), max(c.a, m.b.y));
    }
    // The sheen: a slanted band of light sweeping across, when lit
    let period = in.size.x + 360.0;
    let pos = fract(globals.time * 0.45 + m.a.w) * period - 180.0;
    let d = (p.x - x0) - pos;
    let band = exp(-d * d / 900.0) * 0.45 + exp(-(d - 46.0) * (d - 46.0) / 120.0) * 0.25;
    c = vec4<f32>(c.rgb + vec3<f32>(band * f * m.b.z), c.a);
    return vec4<f32>(c.rgb, c.a * cov);
}
