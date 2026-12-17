// The change of screen: a dark slanted band full of speed streaks rushes across, volt on its leading edge
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Wipe {
    // progress (0..1), direction (1 or -1), _, _
    a: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> w: Wipe;

const DARK: vec3<f32> = vec3<f32>(0.025, 0.03, 0.045);
const VOLT: vec3<f32> = vec3<f32>(0.80, 1.0, 0.0);

fn hash(x: f32) -> f32 {
    return fract(sin(x * 91.3458) * 47453.5453);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let aspect = in.size.x / max(in.size.y, 1.0);
    var u = in.uv.x;
    if w.a.y < 0.0 {
        u = 1.0 - u;
    }
    let x = u * aspect + (1.0 - in.uv.y) * 0.35;
    let span = aspect + 0.35;
    let lead = -0.05 + w.a.x * (span + 2.4);
    let tail = lead - span - 0.5;
    if x > lead || x < tail {
        return vec4<f32>(0.0);
    }
    let from_lead = lead - x;
    let from_tail = x - tail;
    var c = DARK;
    // Speed streaks
    let row = floor(in.uv.y * 90.0);
    let h = hash(row);
    let streak = fract(x * (0.4 + h) + hash(row + 7.0) - w.a.x * 3.0);
    if h > 0.7 && streak < 0.3 {
        c = mix(c, vec3<f32>(1.0), 0.10 + 0.1 * hash(row + 2.0));
    } else if h < 0.06 && streak < 0.4 {
        c = mix(c, VOLT, 0.5);
    }
    // The leading edge: a volt bar, a gap, a thinner one
    if from_lead < 0.045 || (from_lead > 0.07 && from_lead < 0.085) {
        c = VOLT;
    }
    // The trailing edge: a thin volt line
    if from_tail < 0.012 {
        c = VOLT;
    }
    return vec4<f32>(c, 1.0);
}
