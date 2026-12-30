// Dark Fantasy Racing Tachometer & Boost Dial (WGSL UiMaterial shader for Monzaire).
// Obsidian iron housing, burnished-gold gothic bezel with diamond finials, engraved outer ring ticks,
// ember-crimson redline arc, glowing fiery needle and integrated boost arc.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct DarkDial {
    // x: rpm_norm (0..1), y: boost_norm (0..1), z: throttle (0..1), w: damage (0..1)
    a: vec4<f32>,
    // x: redline_start (0..1), y: flash (0..1), z: speed_norm (0..1), w: opacity
    b: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> u: DarkDial;

const W: f32 = 248.0;
const H: f32 = 248.0;
const CX: f32 = 124.0;
const CY: f32 = 126.0;

const OBSIDIAN: vec3<f32> = vec3<f32>(0.014, 0.017, 0.024);
const IRON: vec3<f32> = vec3<f32>(0.055, 0.062, 0.078);
const GOLD_DIM: vec3<f32> = vec3<f32>(0.42, 0.31, 0.16);
const GOLD: vec3<f32> = vec3<f32>(0.82, 0.64, 0.34);
const GOLD_BRIGHT: vec3<f32> = vec3<f32>(1.0, 0.86, 0.56);
const EMBER: vec3<f32> = vec3<f32>(1.0, 0.16, 0.09);
const EMBER_HOT: vec3<f32> = vec3<f32>(1.0, 0.55, 0.18);
const BOOST_CYAN: vec3<f32> = vec3<f32>(0.20, 0.78, 1.0);

fn polar(c: vec2<f32>, r: f32, deg: f32) -> vec2<f32> {
    let a = radians(deg);
    return c + r * vec2<f32>(sin(a), -cos(a));
}

fn sd_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return length(pa - ba * h);
}

fn sd_diamond(p: vec2<f32>, c: vec2<f32>, r: vec2<f32>) -> f32 {
    let q = abs(p - c) / r;
    return (q.x + q.y - 1.0) * min(r.x, r.y) * 0.7071;
}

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

fn over(acc: Acc, rgb: vec3<f32>, alpha: f32) -> Acc {
    var o: Acc;
    o.rgb = rgb * alpha + acc.rgb * (1.0 - alpha);
    o.a = alpha + acc.a * (1.0 - alpha);
    return o;
}

fn cover(sd: f32, aa: f32) -> f32 {
    return clamp(0.5 - sd / aa, 0.0, 1.0);
}

fn rpm_angle(f: f32) -> f32 {
    return -135.0 + 270.0 * clamp(f, 0.0, 1.0);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * vec2<f32>(W, H);
    let aa = W / max(in.size.x, 1.0);
    let c = vec2<f32>(CX, CY);
    let dist = length(p - c);
    let rpm = clamp(u.a.x, 0.0, 1.0);
    let boost = clamp(u.a.y, 0.0, 1.0);
    let dmg = clamp(u.a.w, 0.0, 1.0);
    let red_start = clamp(u.b.x, 0.65, 0.92);
    let op = clamp(u.b.w, 0.4, 1.0);

    var acc: Acc;
    acc.rgb = vec3<f32>(0.0);
    acc.a = 0.0;

    // Outer gothic dark-iron halo & main obsidian dial plate
    let outer_sd = dist - 108.0;
    acc = over(acc, OBSIDIAN, cover(outer_sd, aa) * 0.92 * op);
    // Subtle outer engraved ring groove
    acc = over(acc, IRON, cover(abs(dist - 100.0) - 5.5, aa) * 0.85 * op);
    // Double burnished-gold hairline bezels
    acc = over(acc, GOLD, cover(abs(dist - 107.2) - 1.05, aa) * 0.88);
    acc = over(acc, GOLD_DIM, cover(abs(dist - 94.0) - 0.85, aa) * 0.78);
    acc = over(acc, GOLD_DIM, cover(abs(dist - 62.0) - 0.75, aa) * 0.55);

    // Subtle engraved runic/architectural notch ticks around outer bezel
    for (var k = 0; k < 24; k++) {
        let a = -150.0 + f32(k) * (300.0 / 23.0);
        let seg = sd_segment(p, polar(c, 96.5, a), polar(c, 103.0, a)) - 0.55;
        acc = over(acc, GOLD_DIM, cover(seg, aa) * 0.36);
    }

    // Gothic diamond finials at 12, 3, and 9 o'clock
    let fin_top = sd_diamond(p, vec2<f32>(CX, CY - 108.0), vec2<f32>(7.0, 12.5));
    let fin_l = sd_diamond(p, vec2<f32>(CX - 108.0, CY), vec2<f32>(11.0, 5.5));
    let fin_r = sd_diamond(p, vec2<f32>(CX + 108.0, CY), vec2<f32>(11.0, 5.5));
    let finials = min(fin_top, min(fin_l, fin_r));
    acc = over(acc, OBSIDIAN, cover(finials - 1.0, aa) * 0.96);
    acc = over(acc, GOLD_BRIGHT, cover(abs(finials) - 0.85, aa) * 0.92);
    // Inner glowing ember gem in top finial
    acc = over(acc, mix(GOLD_BRIGHT, EMBER, rpm), cover(sd_diamond(p, vec2<f32>(CX, CY - 108.0), vec2<f32>(2.4, 4.4)), aa));

    // Background RPM track (-135 deg to +135 deg)
    let track_sd = sd_arc(p, c, 82.0, -135.0, 135.0) - 4.2;
    acc = over(acc, IRON, cover(track_sd, aa) * 0.9);

    // Redline warning zone (ember crimson)
    let red_from = rpm_angle(red_start);
    let red_zone_sd = sd_arc(p, c, 82.0, red_from, 135.0) - 4.0;
    acc = over(acc, EMBER, cover(red_zone_sd, aa) * 0.32);

    // Active RPM fill arc with warm gold-to-ember glow
    if (rpm > 0.008) {
        let cur_a = rpm_angle(rpm);
        let fill_sd = sd_arc(p, c, 82.0, -135.0, cur_a) - 3.6;
        let ang_here = degrees(atan2(p.x - c.x, -(p.y - c.y)));
        let t_arc = clamp((ang_here + 135.0) / 270.0, 0.0, 1.0);
        let col = mix(GOLD, EMBER, smoothstep(red_start - 0.14, red_start + 0.05, t_arc));
        // Soft bloom halo behind active arc
        let halo = exp(-max(fill_sd, 0.0) * 0.28) * 0.35;
        acc = over(acc, col, clamp(cover(fill_sd, aa) + halo, 0.0, 1.0));
    }

    // Major & minor tachometer ticks (0..9)
    for (var i = 0; i <= 18; i++) {
        let f = f32(i) / 18.0;
        let a = rpm_angle(f);
        let major = (i % 2) == 0;
        let r0 = select(74.5, 70.0, major);
        let r1 = 87.0;
        let w = select(0.55, 1.15, major);
        let seg = sd_segment(p, polar(c, r0, a), polar(c, r1, a)) - w;
        let is_red = f >= red_start;
        let tcol = select(select(GOLD_DIM, GOLD_BRIGHT, major), EMBER, is_red);
        acc = over(acc, tcol, cover(seg, aa) * select(0.55, 0.92, major));
    }

    // Sweeping fiery tachometer needle
    let na = rpm_angle(rpm);
    let n_tip = polar(c, 88.0, na);
    let n_base = polar(c, 58.0, na);
    let n_sd = sd_segment(p, n_base, n_tip) - 1.5;
    let n_glow = exp(-max(n_sd, 0.0) * 0.34) * 0.65;
    acc = over(acc, EMBER_HOT, n_glow);
    acc = over(acc, GOLD_BRIGHT, cover(n_sd, aa));

    // Bottom boost/integrity mini arc (between +148 and +212 deg -> -148..-212 wrapped as bottom arc via y flip)
    let bot_c = vec2<f32>(CX, CY);
    let b_ang = degrees(atan2(p.x - bot_c.x, p.y - bot_c.y)); // 0 at 6 o'clock
    if (abs(b_ang) <= 36.0) {
        let b_sd = abs(length(p - bot_c) - 96.0) - 2.6;
        acc = over(acc, IRON, cover(b_sd, aa) * 0.85);
        let frac = (b_ang + 36.0) / 72.0;
        if (frac <= boost) {
            let bcol = mix(BOOST_CYAN, GOLD_BRIGHT, frac);
            acc = over(acc, bcol, cover(b_sd, aa) * 0.95);
        }
    }

    // Subtle crimson edge pulse when car is heavily damaged
    if (dmg > 0.35) {
        let ring = abs(dist - 62.0) - 1.5;
        acc = over(acc, EMBER, cover(ring, aa) * (dmg - 0.35) * 1.1);
    }

    if (acc.a <= 0.0001) {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(acc.rgb / acc.a, acc.a);
}
