// SPDX-License-Identifier: Apache-2.0
// A graphics card on a stand, for Rattle's verified ray tracer. Lengths are in millimeters.
// Made only of blocks and balls, since those are the two shapes the renderer proves things about.

use crate::tools::props::{Material, paint, rgb};
use crate::tools::random::Random;
use crate::tools::ties::untie;
use crate::tools::vector::{UP, V, point, v};
use optics::{Camera, Point, Scene, Sun, Thing};
use std::f64::consts::TAU;

const UNITS_PER_MM: f64 = 24.0;

fn p(x: f64, y: f64, z: f64) -> Point {
    point(v(x, y, z) * UNITS_PER_MM)
}

fn mm(length: f64) -> i16 {
    (length * UNITS_PER_MM).round() as i16
}

fn bx(m: Material, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Thing {
    m.block(mm(x.0)..mm(x.1), mm(y.0)..mm(y.1), mm(z.0)..mm(z.1))
}

fn ball(m: Material, x: f64, y: f64, z: f64, r: f64) -> Thing {
    m.ball(p(x, y, z), mm(r))
}

/// One fan facing the camera (+z): a dark well, curved blades, a hub and a lit ring.
fn fan(t: &mut Vec<Thing>, cx: f64, cy: f64, face: f64, ring: Material) {
    let well = paint(6, 6, 8);
    let mut r = 4.0;
    while r < 45.0 {
        let n = (TAU * r / 3.0).ceil() as i32;
        for k in 0..n {
            let a = TAU * k as f64 / n as f64;
            t.push(ball(well, cx + r * a.cos(), cy + r * a.sin(), face - 1.5, 2.4));
        }
        r += 3.0;
    }
    let blade = paint(28, 30, 34).gloss(70);
    // GPU_SPIN from 0 to 1 turns the blades by one blade gap (40 degrees), so frames loop.
    let spin: f64 = std::env::var("GPU_SPIN").ok().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    for b in 0..9 {
        let start = TAU * (b as f64 + spin) / 9.0;
        let mut s = 12.0;
        while s < 41.0 {
            let a = start + (s - 12.0) * 0.022;
            for w in 0..3 {
                let aw = a + w as f64 * 0.05;
                t.push(ball(blade, cx + s * aw.cos(), cy + s * aw.sin(), face + 1.0 + w as f64 * 0.6, 1.6));
            }
            s += 2.0;
        }
    }
    t.push(ball(paint(14, 14, 16).gloss(200), cx, cy, face + 1.0, 12.0));
    t.push(ball(paint(200, 205, 215).gloss(255), cx, cy, face + 9.5, 4.0));
    for k in 0..120 {
        let a = TAU * k as f64 / 120.0;
        t.push(ball(ring, cx + 46.0 * a.cos(), cy + 46.0 * a.sin(), face + 0.5, 1.6));
    }
}

pub fn scene(width: u16, height: u16) -> Scene {
    let mut t = Vec::new();
    let gunmetal = paint(20, 21, 25).gloss(120);
    let silver = paint(150, 155, 165).gloss(230);
    let black = paint(10, 10, 12).gloss(40);
    let gold = paint(250, 190, 80).gloss(255);
    let cyan = paint(40, 200, 250).glow(30, 160, 250);
    let violet = paint(150, 60, 250).glow(130, 40, 250);

    // The desk, a mirror-dark top, and a wall with a violet light strip behind.
    t.push(bx(paint(18, 18, 22).gloss(90), (-1300.0, 1300.0), (-30.0, 0.0), (-500.0, 900.0)));
    t.push(bx(paint(10, 11, 16), (-1300.0, 1300.0), (0.0, 900.0), (-520.0, -500.0)));
    t.push(bx(violet, (-700.0, 700.0), (190.0, 194.0), (-500.0, -496.0)));

    // A low stand that holds the card upright.
    t.push(bx(black, (-130.0, 130.0), (0.0, 8.0), (-30.0, 60.0)));
    t.push(bx(silver, (-130.0, 130.0), (8.0, 10.0), (-30.0, 60.0)));

    // The card: backplate, board, shroud, heatsink fins on top, light strip, bracket, gold fingers.
    let (x0, x1, y0, y1) = (-150.0, 150.0, 22.0, 136.0);
    t.push(bx(silver, (x0, x1), (y0, y1), (-6.0, -2.0)));
    t.push(bx(black, (x0, x1 + 6.0), (y0 - 6.0, y1), (-2.0, 2.0)));
    t.push(bx(gunmetal, (x0, x1), (y0, y1), (2.0, 40.0)));
    let mut x = x0 + 6.0;
    while x < x1 - 6.0 {
        t.push(bx(silver, (x, x + 1.2), (y1, y1 + 7.0), (5.0, 37.0)));
        x += 3.2;
    }
    t.push(bx(cyan, (x0 + 10.0, x1 - 10.0), (y1 - 5.0, y1 - 3.0), (40.0, 41.0)));
    t.push(bx(silver, (x0 - 8.0, x0), (10.0, 150.0), (-6.0, 44.0)));
    let mut sy = 30.0;
    while sy < 140.0 {
        t.push(bx(paint(6, 6, 8), (x0 - 8.5, x0 - 7.5), (sy, sy + 7.0), (4.0, 36.0)));
        sy += 11.0;
    }
    let mut gx = -40.0;
    while gx < 60.0 {
        t.push(bx(gold, (gx, gx + 1.6), (y0 - 14.0, y0 - 6.0), (-1.0, 1.0)));
        gx += 2.4;
    }
    for (i, cx) in [-96.0, 0.0, 96.0].iter().enumerate() {
        let ring = if i == 1 { violet } else { cyan };
        fan(&mut t, *cx, 79.0, 40.0, ring);
    }

    let camera = camera(v(250.0, 190.0, 680.0), v(0.0, 70.0, 0.0));
    Scene {
        things: untie(t),
        sun: Sun { center: p(-900.0, 1000.0, 700.0), radius: 260, color: rgb(70, 72, 86) },
        sky: rgb(4, 5, 10),
        camera,
        width,
        height,
        noise: Random(0).throws(),
    }
}

fn camera(eye: V, target: V) -> Camera {
    let ahead = (target - eye).unit();
    let side = ahead.cross(UP).unit();
    let (right, down) = (side * 640.0, ahead.cross(side) * 360.0);
    let corner = ahead * 1135.0 - (right + down) * 0.5;
    Camera { eye: p(eye.x, eye.y, eye.z), corner: point(corner * UNITS_PER_MM), right: point(right * UNITS_PER_MM), down: point(down * UNITS_PER_MM) }
}
