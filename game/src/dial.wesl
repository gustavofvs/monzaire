// The twin-ring cockpit dial of the single-seater HUD (ported from LibreCorsa's F1-Like HUD, AGPL-3.0): one sculpted
// dark housing, the battery ring with its power-flow arc on the left, the revs ring with pedal bars on the right.
// Drawn in the dial's own 386 × 128 units, anti-aliased by the node's size on screen.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Dial {
    // soc, flow (-1..1), rpm share, has battery (0/1)
    a: vec4<f32>,
    // brake, throttle, fuel share, housing opacity
    b: vec4<f32>,
    soc_color: vec4<f32>,
    rpm_color: vec4<f32>,
    flow_color: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> dial: Dial;

const W: f32 = 386.0;
const H: f32 = 128.0;
const LCX: f32 = 60.0;
const RCX: f32 = 326.0;
const CY: f32 = 64.0;
const CHALK: vec3<f32> = vec3<f32>(0.913, 0.933, 0.955);
const VOID: vec3<f32> = vec3<f32>(0.0025, 0.0028, 0.004);

fn ring_angle(f: f32) -> f32 {
    return -140.0 + 280.0 * clamp(f, 0.0, 1.0);
}

// A point on a circle at an angle in degrees, 0 at twelve o'clock, clockwise
fn polar(c: vec2<f32>, r: f32, deg: f32) -> vec2<f32> {
    let a = radians(deg);
    return c + r * vec2<f32>(sin(a), -cos(a));
}

fn sd_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h);
}

fn sd_round_box(p: vec2<f32>, c: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p - c) - half + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

// Distance to an arc of radius r from one angle to another (round caps)
fn sd_arc(p: vec2<f32>, c: vec2<f32>, r: f32, a_from: f32, a_to: f32) -> f32 {
    let d = p - c;
    let ang = degrees(atan2(d.x, -d.y));
    if (ang >= a_from && ang <= a_to) {
        return abs(length(d) - r);
    }
    return min(length(p - polar(c, r, a_from)), length(p - polar(c, r, a_to)));
}

struct Acc {
    rgb: vec3<f32>,
    a: f32,
}

// Paint a colour over what is there with this coverage
fn over(acc: Acc, rgb: vec3<f32>, alpha: f32) -> Acc {
    var o: Acc;
    o.rgb = rgb * alpha + acc.rgb * (1.0 - alpha);
    o.a = alpha + acc.a * (1.0 - alpha);
    return o;
}

fn cover(sd: f32, aa: f32) -> f32 {
    return clamp(0.5 - sd / aa, 0.0, 1.0);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * vec2<f32>(W, H);
    let aa = W / max(in.size.x, 1.0);
    let lc = vec2<f32>(LCX, CY);
    let rc = vec2<f32>(RCX, CY);
    let soc = dial.a.x;
    let flow = dial.a.y;
    let rpm = dial.a.z;
    let has_ers = dial.a.w > 0.5;
    var acc: Acc;
    acc.rgb = vec3<f32>(0.0);
    acc.a = 0.0;

    // Housing: two pods joined by the raised bridge
    let pods = min(length(p - lc) - 56.0, length(p - rc) - 56.0);
    let bridge = sd_round_box(p, vec2<f32>(193.0, 64.0), vec2<f32>(86.0, 59.0), 16.0);
    let shape = smin(pods, bridge, 10.0);
    acc = over(acc, VOID, cover(shape, aa) * dial.b.w);
    acc = over(acc, CHALK, cover(abs(shape) - 0.55, aa) * 0.14);

    // Machined pod bezels
    acc = over(acc, CHALK, cover(abs(length(p - lc) - 53.0) - 0.5, aa) * 0.07);
    acc = over(acc, CHALK, cover(abs(length(p - rc) - 53.0) - 0.5, aa) * 0.07);

    // Left pod: battery charge (or fuel) and the motor's power flow
    acc = over(acc, CHALK, cover(sd_arc(p, lc, 46.0, -140.0, 140.0) - 3.5, aa) * 0.1);
    let fill = select(dial.b.z, soc, has_ers);
    if (fill > 0.005) {
        acc = over(acc, dial.soc_color.rgb, cover(sd_arc(p, lc, 46.0, -140.0, ring_angle(fill)) - 3.5, aa));
    }
    for (var i = 1; i <= 3; i++) {
        let a = ring_angle(f32(i) * 0.25);
        acc = over(acc, VOID, cover(sd_segment(p, polar(lc, 42.2, a), polar(lc, 49.8, a)) - 0.8, aa));
    }
    if (has_ers) {
        acc = over(acc, CHALK, cover(sd_arc(p, lc, 37.0, -140.0, 140.0) - 1.25, aa) * 0.08);
        if (abs(flow) > 0.02) {
            let a_from = select(flow * 140.0, 0.0, flow > 0.0);
            let to = select(0.0, flow * 140.0, flow > 0.0);
            acc = over(acc, dial.flow_color.rgb, cover(sd_arc(p, lc, 37.0, a_from, to) - 1.4, aa));
        }
    }

    // Right pod: the revs and their ticks
    acc = over(acc, CHALK, cover(sd_arc(p, rc, 46.0, -140.0, 140.0) - 3.25, aa) * 0.1);
    if (rpm > 0.005) {
        acc = over(acc, dial.rpm_color.rgb, cover(sd_arc(p, rc, 46.0, -140.0, ring_angle(rpm)) - 3.25, aa));
    }
    for (var i = 0; i < 9; i++) {
        let a = ring_angle(f32(i) / 8.0);
        let o = select(0.22, 0.5, i >= 7);
        acc = over(acc, CHALK, cover(sd_segment(p, polar(rc, 38.5, a), polar(rc, 41.2, a)) - 0.55, aa) * o);
    }

    // Brake (left, filling outwards from the middle) and throttle (right) at six o'clock
    let brake = dial.b.x;
    let throttle = dial.b.y;
    acc = over(acc, CHALK, cover(sd_round_box(p, vec2<f32>(313.0, 108.0), vec2<f32>(11.0, 2.0), 2.0), aa) * 0.1);
    acc = over(acc, CHALK, cover(sd_round_box(p, vec2<f32>(339.0, 108.0), vec2<f32>(11.0, 2.0), 2.0), aa) * 0.1);
    if (brake > 0.01) {
        let w = 11.0 * brake;
        acc = over(acc, vec3<f32>(1.0, 0.024, 0.045), cover(sd_round_box(p, vec2<f32>(324.0 - w, 108.0), vec2<f32>(w, 2.0), 2.0), aa));
    }
    if (throttle > 0.01) {
        let w = 11.0 * throttle;
        acc = over(acc, vec3<f32>(0.0, 0.79, 0.18), cover(sd_round_box(p, vec2<f32>(328.0 + w, 108.0), vec2<f32>(w, 2.0), 2.0), aa));
    }

    if (acc.a <= 0.0001) {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(acc.rgb / acc.a, acc.a);
}
