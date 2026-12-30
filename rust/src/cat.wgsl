struct Prim {
    a: vec4f,
    b: vec4f,
    sh: vec4f,
    up: vec4f,
    info: vec4f,
}
struct U {
    view: vec4f,
    headC: vec4f,
    headF: vec4f,
    headL: vec4f,
    headU: vec4f,
    fur: vec4f,
    fur2: vec4f,
    eye: vec4f,
    pupil: vec4f,
    outline: vec4f,
    lineC: vec4f,
    inner: vec4f,
    acc: vec4f,
    noseColor: vec4f,
    padColor: vec4f,
    rightEye: vec4f,  // Legacy hosts pass the old paw axis here with w = 0.
    p1: vec4f,
    p2: vec4f,
    p3: vec4f,
    rightPupil: vec4f,
    coat: array<vec4f,21>,
}

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var<uniform> pr: array<Prim,192>;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32(i & 2u), f32((i << 1u) & 2u));
    return vec4f(p * 2 - 1, 0, 1);
}

fn cross2(a: vec2f, b: vec2f) -> f32 { return a.x * b.y - a.y * b.x; }
// Exact distance to a capsule whose ends have different radii.
fn cone(p: vec2f, a: vec2f, b: vec2f, ra: f32, rb: f32) -> f32 {
    var ba: vec2f = b - a; var l2: f32 = dot(ba, ba); var dr: f32 = ra - rb;
    if (l2 <= dr * dr + 1e-4) { return min(length(p - a) - ra, length(p - b) - rb); }
    var l: f32 = sqrt(l2); var d: vec2f = ba / l; var q: vec2f = p - a; var w: vec2f = vec2f(abs(cross2(d, q)), dot(d, q));
    var s: f32 = dr / l; var c: f32 = sqrt(1 - s * s); var k: f32 = dot(w, vec2f(-s, c));
    if (k < 0) { return length(w) - ra; }
    if (k > c * l) { return length(w - vec2f(0, l)) - rb; }
    return dot(w, vec2f(c, s)) - ra;
}
fn smin(a: f32, b: f32, k: f32) -> f32 { if (k < 0.01) { return min(a, b); } var h: f32 = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
fn cover(d: f32, aa: f32) -> f32 { return clamp(0.5 - d / aa, 0.0, 1.0); }
fn hash(p: vec2f) -> f32 { return fract(sin(dot(p, vec2f(41.3, 289.1))) * 43758.5); }

fn dye(base: vec3f, idx: i32, mask: f32) -> vec3f {
    let tint = u.coat[idx];
    return mix(base, tint.rgb, tint.a * mask);
}

fn shade(at: vec2f) -> vec4f {
    var s: f32 = u.view.x; var aa: f32 = 1.3 / s;
    var p: vec2f = vec2f(at.x, u.view.y - at.y) / s;
    var n: i32 = i32(u.view.z);
    var D: f32 = 1e3; var best: f32 = -1e4; var nearest: f32 = 1e3; var S: f32 = 1e3; var dh: f32 = 1e3; var headZ: f32 = -1e4; var dl: f32 = 1e3; var legZ: f32 = -1e4;
    var contact: f32 = 1e3; var win: i32 = 0; var near: i32 = 0; var wt: f32 = 0; var nt: f32 = 0; var nrm: vec3f = vec3f(0, 0, 1);
    for (var i: i32 = 0; i < n; i++) {
        var q: Prim = pr[i];
        // Pad spheres are part of the same depth pass as the paw and body.
        // They have no separate ground shadow or silhouette smoothing.
        if (q.info.x == 13.0) {
            let delta = p - q.a.xy;
            let h2 = q.a.w * q.a.w - dot(delta, delta);
            if (h2 > 0.0) {
                let h = sqrt(h2);
                let zPad = q.a.z + h;
                D = min(D, length(delta) - q.a.w);
                if (zPad > best) {
                    best = zPad; win = i; wt = 0.0;
                    nrm = vec3f(delta, h) / q.a.w;
                }
            }
            continue;
        }
        var d: f32 = cone(p, q.a.xy, q.b.xy, q.a.w, q.b.w);
        D = smin(D, d, q.up.w);
        var ba: vec2f = q.b.xy - q.a.xy; var t: f32 = clamp(dot(p - q.a.xy, ba) / max(dot(ba, ba), 1e-3), 0.0, 1.0);
        var r: f32 = mix(q.a.w, q.b.w, t); var z: f32 = mix(q.a.z, q.b.z, t);
        var piece: i32 = i32(q.info.x);
        if (d < nearest) { nearest = d; near = i; nt = t; }
        if (d < 0) {
            // Maximize the front surface depth along the tapered capsule.
            // For a ray through p, the squared half-chord is B + 2*C*t - A*t*t.
            let axis = q.b.xyz - q.a.xyz;
            let dr = q.b.w - q.a.w;
            let rel = p - q.a.xy;
            let A = dot(ba,ba) - dr*dr;
            let B = q.a.w*q.a.w - dot(rel,rel);
            let C = dot(rel,ba) + q.a.w*dr;
            if (A > 0.0001) {
                let mid = C/A;
                let h2 = max(0.0,B+C*mid);
                t = clamp(mid + axis.z*sqrt(h2/(A*(A+axis.z*axis.z))),0.0,1.0);
            } else {
                let farH = B + 2.0*C - A;
                let useB = B < 0.0 || (farH >= 0.0 && axis.z + sqrt(max(0.0,farH)) > sqrt(max(0.0,B)));
                t = select(0.0,1.0,useB);
            }
            z = q.a.z + axis.z*t;
            r = mix(q.a.w,q.b.w,t);
            var off: vec2f = p - mix(q.a.xy, q.b.xy, t); var h: f32 = sqrt(max(r * r - dot(off, off), 0.0));
            var zz: f32 = z + h;
            if (zz > best) { best = zz; win = i; wt = t; nrm = vec3f(off, h) / r; }
        }
        if (piece == 2) { if (d < dh) { dh = d; headZ = z; } }
        if ((piece == 4 || piece == 6) && d > 0 && d < dl) { dl = d; legZ = z; }
        if (piece == 14) { continue; }
        // The shadow lies on the ground, so it is as squashed as the ground is.
        var gy: vec2f = vec2f(1, 2.1); var ds: f32 = cone(p * gy, q.sh.xy * gy, q.sh.zw * gy, q.a.w * 0.85, q.b.w * 0.85);
        S = smin(S, ds, 6.0); if (piece == 7) { contact = min(contact, ds); }
    }
    if (best < -9e3) { win = near; wt = nt; }
    var w: Prim = pr[win];
    var piece: i32 = i32(w.info.x); var pat: i32 = i32(u.p1.x);
    var T: f32 = select(mix(w.info.y, w.info.z, wt), wt, piece == 7); var dorsal: f32 = dot(nrm, w.up.xyz);
    var vF: vec3f = u.headF.xyz; var vL: vec3f = u.headL.xyz; var vU: vec3f = u.headU.xyz;
    var hq: vec2f = (p - u.headC.xy) / u.headC.w; var hh: f32 = 1 - dot(hq, hq);
    var hv: vec3f = vec3f(hq, sqrt(max(hh, 0.0)));
    var f: f32 = dot(hv, vF); var l: f32 = dot(hv, vL); var uu: f32 = dot(hv, vU);
    var isHead: bool = piece == 2 || piece == 12;

    var col: vec3f = u.fur.rgb; var m: f32 = 0;
    if (piece <= 9 || piece == 12) {
        if (pat == 1) {
            var wv: f32 = 0.04 * sin(dorsal * 5);
            if (piece == 0 || piece == 1) { var b: f32 = abs(fract((T + (select(0.0, 0.1, piece == 1)) + wv) * 3.4) - 0.5) * 2; m = smoothstep(0.0, 0.12, b - mix(1.02, 0.60, clamp(dorsal * 0.75 + 0.55, 0.0, 1.0))); }
            else if (piece == 9) { var b: f32 = abs(fract(T * 5.5) - 0.5) * 2; m = smoothstep(0.0, 0.15, b - 0.5); }
            else if (piece >= 3 && piece <= 6) { var b: f32 = abs(fract(T * 4 + 0.2) - 0.5) * 2; m = smoothstep(0.0, 0.15, b - 0.72) * step(0.2, T); }
            else if (piece == 2 && hh > 0) {
                var a: f32 = max(0.0, 1 - smoothstep(0.35, 0.95, uu));
                for (var k: i32 = -1; k <= 1; k++) { var len: f32 = select(0.42, 0.30, k == 0); m = max(m, (1 - smoothstep(0.03, 0.065, abs(l - f32(k) * 0.2))) * smoothstep(len, len + 0.08, uu)); }
                if (abs(l) > 0.72) { m = max(m, 1 - smoothstep(0.03, 0.06, min(abs(uu - 0.02), abs(uu + 0.24)))); }

            }
        } else if (pat == 2) {
            if (piece == 0) { m = smoothstep(0.12, 0.2, -dorsal - 0.1); }
            if (piece == 1) { m = smoothstep(0.0, 0.1, -dorsal - 0.15); }
            if (piece == 7) { m = 1.0; }
            if (piece == 4 || piece == 6) { m = smoothstep(0.72, 0.76, T); }
            if (piece == 9) { m = smoothstep(0.74, 0.76, T); }
            if (piece == 2 && hh > 0 && f > 0) { m = max(smoothstep(0.0, 0.06, 0.50 - length(vec2f(l * 0.95, uu + 0.52))), smoothstep(0.0, 0.03, 0.10 - abs(l) - max(0.0, uu) * 0.12) * step(uu, 0.7) * step(-0.5, uu) * (select(1.0, 0.0, u.p3.z == 1))); }
            if (piece == 12) { m = step(dorsal, 0.25); }
        } else if (pat == 3) {
            if (piece == 0) { m = step(0.42, sin(T * 6.5 + 1.2) * 0.7 + dorsal * 0.75); }
            if (piece == 2 && hh > 0) { m = step(0.0, l * 1.1 + uu * 0.55 - 0.28 + 0.06 * sin(uu * 9)); }
            if (piece == 8) { m = select(0.0, 1.0, w.info.w > 0); }
            if (piece == 9) { m = step(0.35, T); }
            if (piece == 5) { m = step(T, 0.3); }
            if (u.p3.z == 4 && piece == 8) { m = 1.0; }
        } else if (pat == 4) {
            if (piece >= 7 && piece <= 9) { m = 1.0; }
            if (piece == 4 || piece == 6) { m = smoothstep(0.45, 1.0, T); }
            if (piece == 2 && hh > 0) { m = 1 - smoothstep(0.45, 0.95, length(vec2f(l, uu + 0.22)) + (select(0.0, 1.0, f < 0))); }
            if (piece == 12) { m = 1.0; }
        } else if (pat == 5) {
            var g: vec2f = select(vec2f(T * 4 + f32(piece) * 3.1, dorsal * 2.1 + 9), vec2f(l, uu) * 2.6 + 7, piece == 2);
            var c: vec2f = floor(g); var o: vec2f = fract(g) - 0.5; var r: f32 = hash(c);
            m = select(0.0, 1 - smoothstep(0.2, 0.28, length(o - (r - 0.5) * 0.3)), r > 0.3);
            if (piece == 2 && f > 0.3 && uu < 0.25) { m = 0.0; }
            if (piece == 7) { m = 0.0; }
        }
        if (pat >= 6) {
            // Cape styles use a fitted mask or an open hood.
            if (piece <= 1 || (piece >= 3 && piece <= 7)) { m = 1.0; }
            if (piece == 2 && hh > 0 && f > 0) {
                let edge = aa / u.headC.w * 1.5;
                if (pat == 6) {
                    let band = abs(uu - 0.03) - 0.27 + 0.10 * abs(l) - 0.05 * (1 - smoothstep(0.0, 0.12, abs(l)));
                    m = cover(max(band, abs(l) - 0.93), edge);
                } else { m = 1 - cover(length(vec2f(l * 0.92, uu + 0.62)) - 0.46, edge); }
            } else if (piece == 2 && pat == 7) { m = 1.0; }
            if (piece == 2 && pat == 6 && hh > 0 && f <= 0) { m = 1 - smoothstep(0.08, 0.12, abs(uu - 0.03)); }
            if (piece == 8 && pat == 7) { m = 1.0; }
        }
        col = mix(col, u.fur2.rgb, clamp(m, 0.0, 1.0));
        if (pat >= 6) {
            var trim = 0.0;
            if (piece == 7) { trim = 1.0; }
            if (piece == 4 || piece == 6) { trim = smoothstep(0.70, 0.74, T); }
            if (piece == 0) { trim = 1 - smoothstep(0.055, 0.075, abs(T - 0.30)); }
            col = mix(col, u.acc.rgb, trim);
        }
        if (u.p3.z == 1 && piece == 7 && pat < 6) { col = u.inner.rgb; }
        if (u.p3.z == 3 && piece == 12) { col = u.fur2.rgb; }                       // bear muzzle
        // Apply local markings before face details and lighting. Narrower regions
        // take priority, so the muzzle and tail tip can be set independently.
        if (piece == 2) {
            let surface = (vec3f(p, max(best, w.a.z - w.a.w)) - u.headC.xyz) / u.headC.w;
            let side = dot(surface,vL);
            let high = dot(surface,vU);
            let front = smoothstep(-0.12,0.08,dot(surface,vF));
            col = dye(col,0,1.0);
            col = dye(col,2,front*smoothstep(-0.02,0.02,side));
            col = dye(col,3,front*(1.0-smoothstep(-0.02,0.02,side)));
            col = dye(col,1,front*smoothstep(0.28,0.36,high+0.16*abs(side)));
            col = dye(col,4,front*(1.0-smoothstep(0.44,0.51,length(vec2f(side*0.94,high+0.53)))));
        } else if (piece == 12) {
            col = dye(col,4,1.0);
        } else if (piece == 8) {
            col = dye(col,select(6,5,w.info.w>0),1.0);
        } else if (piece == 1) {
            col = dye(col,7,1.0);
            col = dye(col,8,smoothstep(0.12,0.25,-dorsal));
        } else if (piece == 0) {
            let underside = 1.0-smoothstep(-0.38,-0.26,dorsal);
            let bib = smoothstep(0.72,0.84,T)*(1.0-smoothstep(0.02,0.25,dorsal));
            col = dye(col,9,1.0-underside);
            col = dye(col,10,underside);
            col = dye(col,8,bib);
        } else if (piece >= 3 && piece <= 6) {
            col = dye(col,11+i32(w.info.w),1.0);
            col = dye(col,15+i32(w.info.w),smoothstep(0.78,0.84,T));
        } else if (piece == 7) {
            col = dye(col,15+i32(w.info.y),1.0);
        } else if (piece == 9) {
            col = dye(col,19,1.0);
            col = dye(col,20,smoothstep(0.75,0.79,T));
        }
    } else if (piece == 10) { col = u.acc.rgb * mix(0.86, 1.0, clamp(nrm.y + 0.7, 0.0, 1.0)); }
    else if (piece == 11) { col = vec3f(0.985, 0.98, 0.96) * mix(0.9, 1.0, clamp(nrm.y + 0.8, 0.0, 1.0)); }
    if (piece == 11 && (w.info.w == 1 || (u.p2.z < 5 && u.p3.w == 1))) { col = vec3f(0.95, 0.75, 0.25) * mix(0.8, 1.05, clamp(nrm.y + 0.7, 0.0, 1.0)); }

    // Gently darker towards the ground, which gives light coats some volume
    col *= mix(vec3f(0.945, 0.925, 0.90), vec3f(1.0), smoothstep(-3.0, -0.6, (p.y - u.headC.y) / u.headC.w));

    // Soft crease where the head or a leg overlaps the body
    if (!isHead && piece != 8 && piece < 10 && headZ > best && dh > 0) { col = mix(col, u.lineC.rgb, cover(abs(dh - 0.5) - 0.3, aa) * 0.85 * smoothstep(0.12, 0.4, vF.z) * smoothstep(-0.35, 0.75, dot(normalize(p - u.headC.xy), normalize(vec2f(-vF.x, -0.45))))); }
    if (piece < 8 && !isHead && legZ + 2 > best && dl < 2) { col = mix(col, u.lineC.rgb, cover(abs(dl - 0.4) - 0.25, aa) * 0.55); }

    // Keep raised paws readable against a coat of the same colour.
    if (piece == 7 && w.info.w > 0) {
        var edge: f32 = 1 - smoothstep(0.22, 0.76, nrm.z);
        col = mix(col, u.lineC.rgb, edge * w.info.w * 0.9);
        col += vec3f(0.095 * w.info.w * max(0.0, nrm.y + 0.25));
    }
    if (piece == 13) {
        var ink = u.padColor.rgb;
        if (u.padColor.w > 0.5) {
            let dark = vec3f(0.141, 0.118, 0.141);
            let apricot = vec3f(1.0, 0.67, 0.36);
            let flip = w.info.y == 1.0 || w.info.y == 2.0;
            let rightToe = (w.info.w > 0.0) != flip;
            if (w.info.z == 0.0) { ink = select(ink, dark, flip); }
            else if (w.info.z == 1.0) { ink = select(dark, ink, rightToe); }
            else { ink = select(apricot, dark, rightToe); }
        }
        let diffuse = clamp(dot(nrm, vec3f(-0.32,0.55,0.77)), 0.0, 1.0);
        col = ink * (0.84 + 0.16 * diffuse) + vec3f(0.075 * pow(diffuse, 8.0));
    }
    if (piece == 14) {
        col = u.inner.rgb * (0.85 + 0.15 * max(0.0, dot(nrm,w.up.xyz)));
    }
    if (piece == 15) {
        let light = max(0.0,dot(nrm,vec3f(-0.32,0.55,0.77)));
        col = w.up.rgb*(0.78+0.22*light) + vec3f(0.095*pow(light,12.0));
    }
    // Face
    if (isHead && hh > 0 && f > 0) {
        // l follows the head's local left axis, including yaw and roll.
        let pupilColor = select(u.pupil.rgb, u.rightPupil.rgb, l < 0.0 && u.rightPupil.w > 0.5);
        let iris = select(u.eye.rgb, u.rightEye.rgb, l < 0.0 && u.rightEye.w > 0.5);
        var es: f32 = 0.245 * u.p2.w; var ex: f32 = 0.43;
        var e: vec2f = vec2f(abs(l) - ex, uu - 0.03) / es; var fw: f32 = max(aa / u.headC.w / es * 1.1 / max(0.3, abs(f)), 0.02);
        if (abs(l) < 1) {
            var mode: i32 = i32(u.p1.z); var opening: f32 = u.p1.w;
            if (mode == 0 && opening < 0.25) { mode = 2; }
            if (mode == 0) {
                var g: vec2f = vec2f(e.x, e.y / mix(0.4, 1.0, opening)); var r: f32 = length(g);
                col = mix(col, iris, cover(r - 1, fw));
                col = mix(col, pupilColor, cover(r - u.p3.y, fw));
                var gl: f32 = select(0.15, 0.24, u.p3.y > 0.8);                              // a glint, on the same side in both eyes
                col = mix(col, vec3f(1.0), cover(length(g - vec2f(-0.24, 0.30)) - gl, fw));
            } else if (mode == 3) {
                var r: f32 = length(e); var a: f32 = atan2(e.y, e.x) / 6.28318 * (select(-1.0, 1.0, l > 0));
                var sp: f32 = abs(fract(r * 2.1 - a - u.view.w * 1.5) - 0.5) * 2;
                col = mix(col, iris, cover(r - 1.05, fw) * smoothstep(0.35, 0.6, sp));
            } else {
                var sg: f32 = select(-1.0, 1.0, mode == 1); var g: vec2f = vec2f(e.x, (e.y * sg + 0.45));
                var arc: f32 = max(abs(length(g) - 1) - 0.17, -(g.y - 0.25));
                var ec: vec3f = select(pupilColor, iris, dot(abs(iris - u.fur.rgb), vec3f(1.0)) > 0.5 && u.p3.y < 0.8);
                if (dot(abs(ec - u.fur.rgb), vec3f(1.0)) < 0.3) { ec = iris; }
                col = mix(col, ec, cover(arc, fw));
            }
        }
        var fa: f32 = aa / u.headC.w * 1.2;
        if (u.p2.x > 0.03) {                                                     // opening mouth
            var k: f32 = u.p2.x; var g: vec2f = vec2f(l, uu + 0.42);
            var mth: f32 = max(length(g / vec2f(0.20, 0.30 * k)) - 1, (g.y - 0.12 * k) / 0.2) * 0.2;
            col = mix(col, vec3f(0.66, 0.13, 0.18), cover(mth, fa));
            col = mix(col, vec3f(0.95, 0.50, 0.52), cover(max(mth, (length((g + vec2f(0, 0.22 * k)) / vec2f(0.13, 0.12)) - 1) * 0.12), fa));
            var tooth: f32 = max(abs(abs(l) - 0.09) - 0.035 * clamp((g.y + 0.02) / (0.12 * k) , 0.0, 1.0), -g.y - 0.02);
            col = mix(col, vec3f(1.0), cover(max(tooth, mth), fa) * step(0.4, k));
        }
        if (u.p2.y >= 0) {                                                      // loading spinner on the forehead
            var g: vec2f = vec2f(l, uu - 0.52); var r: f32 = length(g); var a: f32 = atan2(g.x, g.y) / 6.28318;
            var cell: f32 = floor(a * 8 + 0.5); var ca: f32 = cell / 8 * 6.28318; var c: vec2f = vec2f(sin(ca), cos(ca)) * 0.155;
            var on: f32 = fract(cell / 8 - u.p2.y);
            var sc: vec3f = select(vec3f(1.0), vec3f(0.1), dot(u.fur.rgb, vec3f(0.33)) > 0.5);
            col = mix(col, sc, cover(length(g - c) - 0.036, fa) * mix(0.15, 1.0, on * on) * step(r, 0.3));
        }
    }
    if (u.p2.z > 0 && isHead && vF.z > -0.25) { // nose, sits on the muzzle tip
        var reach: f32 = select(select(select(0.97, 1.12, u.p3.z == 3), 1.36, u.p3.z == 4), 1.34, u.p3.z == 1);
        var c: vec2f = u.headC.xy + (vF.xy * reach - vU.xy * (select(0.26, 0.24, reach > 1.05))) * u.headC.w;
        var g: vec2f = (p - c) / u.headC.w;
        var w2: f32 = (select(0.085, 0.15, reach > 1.05)) * max(0.55, abs(vF.z)); var h2: f32 = select(0.06, 0.11, reach > 1.05);
        col = mix(col, u.noseColor.rgb, cover((length(g / vec2f(w2, h2)) - 1) * h2, aa / u.headC.w));
    }

    var inside: f32 = cover(D, aa); var ow: f32 = u.p1.y; var rim: f32 = cover(D - ow, aa);
    var shadow: f32 = u.p3.x * (0.85 * (1 - smoothstep(-12.0, 9.0, S)) + 0.75 * (1 - smoothstep(-5.0, 8.0, contact)));
    var halo: f32 = 0.10 * (1 - smoothstep(ow, ow + 3.5, D));                             // keeps the white edge readable on white pages
    var c: vec4f = vec4f(0, 0, 0, max(shadow, halo));
    c = c * (1 - rim) + vec4f(u.outline.rgb, 1) * rim;
    c = c * (1 - inside) + vec4f(col, 1) * inside;
    return c;
}
// Coat markings have hard edges, so pixels where the colour changes are drawn from four samples.
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    var c: vec4f = shade(pos.xy); var e: vec3f = fwidth(c.rgb);
    if (max(e.x, max(e.y, e.z)) < 0.06) { return c; }
    return (shade(pos.xy + vec2f(-0.125, -0.375)) + shade(pos.xy + vec2f(0.375, -0.125)) + shade(pos.xy + vec2f(-0.375, 0.125)) + shade(pos.xy + vec2f(0.125, 0.375))) * 0.25;
}
