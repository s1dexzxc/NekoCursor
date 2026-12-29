use crate::maths::{cos, sin, PI};
use crate::poses::{Act, Animator, EyeMode};
use crate::renderer::{Surface, RENDERER};
use crate::rig::{Rig, RigFrame};
use crate::style::{Animal, Style};
use crate::toys::Plaything;

pub fn render_live(to: &mut Surface, a: &Animator, s: &Style, scale: f32, ox: f32, oy: f32, bones: bool) {
    let f = Rig::build(a.pose, s, a.heading + a.spin(), a.eyes(), if a.act == Act::Loading { (a.time * 1.1).fract() } else { -1.0 }, a.time, 1.0);
    if s.animal == Animal::Picture {
        to.clear();
        draw_picture_sticker(to, a, s, scale, ox, oy);
    } else {
        RENDERER.lock().unwrap().draw(&f, to, scale, ox, oy);
    }
    draw_effects(to, a, &f, s, scale, ox, oy, bones && s.animal != Animal::Picture);
}

pub fn render_still(s: &Style, act: Act, t: f32, heading: f32, scale: f32, crop: (f32, f32, f32, f32), shadow: f32) -> Surface {
    let w = (crop.2 * scale).max(1.0) as i32;
    let h = (crop.3 * scale).max(1.0) as i32;
    let mut a = Animator { heading, ..Default::default() };
    if act == Act::Walk { a.gait = 1.6; } else if act == Act::Run { a.gait = 2.6; }
    a.play(act, true);
    a.t = t; a.time = t; a.phase = t * a.gait;
    let mut to = Surface::new(w, h);
    if s.animal == Animal::Picture {
        to.clear();
        draw_picture_sticker(&mut to, &a, s, scale, crop.0, crop.1);
    } else {
        let f = Rig::build(a.pose, s, heading, a.eyes(), -1.0, t, shadow);
        RENDERER.lock().unwrap().draw(&f, &mut to, scale, crop.0, crop.1);
    }
    to
}

pub fn render_head_icon(s: &Style, px: i32) -> Vec<u8> {
    let side = if s.animal == Animal::Bunny { 106.0 } else { 78.0 };
    let scale = px as f32 / side;
    let mut a = Animator { heading: -1.75, ..Default::default() };
    a.play(Act::Sit, true);
    let mut pose = a.pose;
    pose.head_pitch = 0.3; pose.head_roll = 0.1; pose.eye_open = 1.0; pose.ear_back = 0.0;
    let mut to = Surface::new(px, px);
    if s.animal == Animal::Picture {
        to.clear();
        draw_picture_sticker(&mut to, &a, s, scale, 120.0 - side / 2.0, 92.0);
    } else {
        let f = Rig::build(pose, s, -1.75, EyeMode::Open, -1.0, 0.0, 0.0);
        RENDERER.lock().unwrap().draw(&f, &mut to, scale, 120.0 - side / 2.0, 92.0);
    }
    let bgra = to.pixels();
    let mut rgba = vec![0u8; (px * px * 4) as usize];
    for i in 0..(px * px) as usize {
        let (b, g, r, al) = (bgra[i * 4], bgra[i * 4 + 1], bgra[i * 4 + 2], bgra[i * 4 + 3]);
        if al > 0 {
            rgba[i * 4] = ((r as u16 * 255) / al as u16).min(255) as u8;
            rgba[i * 4 + 1] = ((g as u16 * 255) / al as u16).min(255) as u8;
            rgba[i * 4 + 2] = ((b as u16 * 255) / al as u16).min(255) as u8;
        }
        rgba[i * 4 + 3] = al;
    }
    rgba
}

fn draw_picture_sticker(to: &mut Surface, a: &Animator, s: &Style, scale: f32, ox: f32, oy: f32) {
    let (r, g, b) = Style::rgb(&s.accent);
    let (or, og, ob) = Style::rgb(&s.outline);
    let bob = sin(a.time * 3.0) * 3.0;
    let cx = (120.0 - ox) * scale;
    let cy = to.h as f32 - (92.0 + bob - oy) * scale;
    let rad = 32.0 * scale;
    fill_circle(to, cx, cy, rad + 3.5 * scale, (or, og, ob, 255));
    fill_circle(to, cx, cy, rad, (r, g, b, 255));
    fill_circle(to, cx - rad * 0.32, cy - rad * 0.15, rad * 0.14, (20, 20, 20, 255));
    fill_circle(to, cx + rad * 0.32, cy - rad * 0.15, rad * 0.14, (20, 20, 20, 255));
}

fn draw_effects(to: &mut Surface, a: &Animator, f: &RigFrame, s: &Style, scale: f32, ox: f32, oy: f32, bones: bool) {
    let th = to.h as f32;
    let pt = |x: f32, y: f32| -> (f32, f32) { ((x - ox) * scale, th - (y - oy) * scale) };
    let accent = Style::rgb(&s.accent);
    let t = a.t;

    if a.toy_show > 0.02 {
        let (spot, _, _) = a.toy.at(a.toy_time);
        let h = a.heading;
        let tx = 120.0 + spot.x * cos(h) - spot.y * sin(h);
        let ty = 58.0 + (spot.x * sin(h) + spot.y * cos(h)) * 0.42 + spot.z * 0.9075;
        let (sx, sy) = pt(tx, ty);
        let r = 8.5 * scale * a.toy_show;
        let col = match a.toy {
            Plaything::Mouse => (154, 166, 181, 255),
            Plaything::Feather => (224, 86, 122, 255),
            Plaything::Fish => (79, 169, 216, 255),
            _ => (accent.0, accent.1, accent.2, 255),
        };
        fill_circle(to, sx, sy, r + 2.0 * scale, (250, 250, 247, 255));
        fill_circle(to, sx, sy, r, col);
    }

    match a.act {
        Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
            let k = (t - 0.09) / 0.3;
            if k > 0.0 && k < 1.0 {
                let way = (sin(a.heading) * 0.42).atan2(cos(a.heading));
                let al = ((1.0 - k) * 230.0) as u8;
                for i in -2..=2 {
                    let q = way + i as f32 * 0.5;
                    let r0 = 9.0 + 7.0 * k;
                    let r1 = r0 + 7.0 * (1.0 - k * 0.6);
                    let (ux, uy) = (cos(q), sin(q) * 0.75);
                    let (x0, y0) = pt(f.paw.x + ux * r0, f.paw.y + uy * r0);
                    let (x1, y1) = pt(f.paw.x + ux * r1, f.paw.y + uy * r1);
                    draw_line(to, x0, y0, x1, y1, 3.6 * scale, (250, 250, 247, al));
                    draw_line(to, x0, y0, x1, y1, 1.7 * scale, (25, 25, 25, al));
                }
            }
        }
        Act::Sleep if t > 1.2 => {
            for i in 0..3 {
                let k = ((t - 1.2) / 2.7 + i as f32 / 3.0).fract();
                let al = ((k * 6.0).min(1.0) * (1.0 - k) * 220.0) as u8;
                let (zx, zy) = pt(f.head.x + 12.0 + 17.0 * k + sin(k * 7.0) * 2.0, f.ear_top.y + 4.0 + 36.0 * k);
                let sz = (5.0 + 5.0 * k) * scale;
                draw_letter_z(to, zx, zy, sz, al);
            }
        }
        Act::Meow => {
            let pop = (t / 0.13).min(1.0);
            let fade = ((t - 0.88) / 0.22).max(0.0f32);
            let size = (0.62 + 0.5 * a.loudness) * (if pop < 1.0 { pop * 1.12 } else { 1.0 }) * (1.0 - fade * 0.35);
            let al = ((1.0 - fade).max(0.0f32) * 255.0) as u8;
            if size > 0.05 && al > 5 {
                let left = if cos(a.heading) > 0.2 { 1.0 } else { -1.0 };
                let bx = (f.head.x + left * 26.0).max(42.0).min(Rig::CANVAS_W - 42.0);
                let by = (f.ear_top.y + 24.0).min(Rig::CANVAS_H - 22.0);
                let (sx, sy) = pt(bx, by);
                let (t1x, t1y) = pt(bx - left * 14.0 * size, by - 24.0 * size);
                let (t2x, t2y) = pt(bx - left * 18.0 * size, by - 32.0 * size);
                let word = if s.word.trim().is_empty() { "MEOW!" } else { s.word.trim() };
                let chars: Vec<char> = word.to_uppercase().chars().take(10).collect();
                let rx = (16.0 + chars.len() as f32 * 3.8).max(28.0) * scale * size;
                let ry = 16.0 * scale * size;
                fill_circle(to, t2x, t2y, 2.8 * scale * size, (255, 255, 255, al));
                fill_circle(to, t1x, t1y, 4.4 * scale * size, (255, 255, 255, al));
                fill_oval(to, sx, sy, rx + 2.0 * scale * size, ry + 2.0 * scale * size, (20, 20, 20, al));
                fill_oval(to, sx, sy, rx, ry, (255, 255, 255, al));
                draw_bubble_text(to, sx, sy, &chars, size * scale, al);
            }
        }
        Act::Purr => {
            for i in 0..4 {
                let k = t / 1.5 - i as f32 * 0.16;
                if k <= 0.0 || k >= 1.0 { continue; }
                let al = ((1.0 - k * k) * 255.0) as u8;
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let (hx, hy) = pt(f.head.x + side * (17.0 + i as f32 * 4.0) + sin(k * 8.0) * 2.0, f.ear_top.y - 8.0 + 34.0 * k);
                let r = (5.5 + (i % 3) as f32 * 1.6) * scale;
                draw_heart(to, hx, hy, r + 1.5 * scale, (250, 250, 247, al));
                draw_heart(to, hx, hy, r, (accent.0, accent.1, accent.2, al));
            }
        }
        Act::Fall if t > 0.8 => {
            let fade = ((t - 0.8) * 5.0).min(1.0) * ((2.6 - t) * 4.0).max(0.0f32).min(1.0);
            let al = (fade * 255.0) as u8;
            if al > 5 {
                for i in 0..5 {
                    let q = i as f32 / 5.0 * 2.0 * PI + t * 4.0;
                    let (sx, sy) = pt(f.head.x + cos(q) * 23.0, f.head.y + 27.0 + sin(q) * 7.0);
                    let r = (4.2 - sin(q)) * scale;
                    fill_circle(to, sx, sy, r + 1.5 * scale, (250, 250, 247, al));
                    fill_circle(to, sx, sy, r, (accent.0, accent.1, accent.2, al));
                }
            }
        }
        _ => {}
    }

    if bones {
        let cols = [(232, 83, 107), (79, 179, 224), (232, 83, 107), (79, 179, 224), (154, 107, 232), (229, 180, 55), (98, 208, 140), (98, 208, 140)];
        for (i, chain) in f.bones.iter().enumerate() {
            let (r, g, b) = cols[i % 8];
            for w in chain.windows(2) {
                let (x0, y0) = pt(w[0].x, w[0].y);
                let (x1, y1) = pt(w[1].x, w[1].y);
                draw_line(to, x0, y0, x1, y1, 1.5 * scale, (r, g, b, 255));
            }
            for q in chain {
                let (qx, qy) = pt(q.x, q.y);
                fill_circle(to, qx, qy, 2.2 * scale, (r, g, b, 255));
                fill_circle(to, qx, qy, 1.3 * scale, (255, 255, 255, 255));
            }
        }
    }
}

pub fn paint_yarn_ball(to: &mut Surface, scale: f32, spin: f32, hex: &str) {
    to.clear();
    let n = to.w as f32;
    let cx = n * 0.5;
    let cy = n * 0.5;
    let r = 16.0 * scale;
    let (cr, cg, cb) = Style::rgb(hex);
    fill_oval(to, cx + 4.0 * scale, cy + 12.0 * scale, 17.0 * scale, 5.5 * scale, (0, 0, 0, 36));
    fill_circle(to, cx, cy, r + 1.8 * scale, (255, 255, 255, 255));
    fill_circle(to, cx, cy, r, (cr, cg, cb, 255));
    for i in -2..=2 {
        let a = spin + i as f32 * 0.55;
        let x0 = cx + cos(a) * r * 0.75;
        let y0 = cy - r * 0.65;
        let x1 = cx + sin(a) * r * 0.75;
        let y1 = cy + r * 0.65;
        draw_line(to, x0, y0, x1, y1, 1.4 * scale, (0, 0, 0, 55));
    }
}

pub fn paint_paw_print(to: &mut Surface, scale: f32, angle: f32, hex: &str) {
    to.clear();
    let cx = to.w as f32 * 0.5;
    let cy = to.h as f32 * 0.5;
    let (r, g, b) = Style::rgb(hex);
    let col = (r, g, b, 220);
    let edge = (255, 255, 255, 190);
    let (ca, sa) = (cos(angle), sin(angle));
    let rot = |lx: f32, ly: f32| -> (f32, f32) { (cx + (lx * ca - ly * sa) * scale, cy + (lx * sa + ly * ca) * scale) };
    let (px, py) = rot(0.0, 2.5);
    fill_circle(to, px, py, 5.4 * scale, edge);
    fill_circle(to, px, py, 4.3 * scale, col);
    for (lx, ly) in [(-5.0, -3.5), (-1.8, -5.5), (1.8, -5.5), (5.0, -3.5)] {
        let (tx, ty) = rot(lx, ly);
        fill_circle(to, tx, ty, 2.6 * scale, edge);
        fill_circle(to, tx, ty, 1.9 * scale, col);
    }
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' | 'А' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' | 'В' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' | 'С' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' | 'Е' | 'Ё' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111],
        'H' | 'Н' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' | 'К' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' | 'М' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' | 'О' | '0' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' | 'Р' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' | 'Т' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' | 'Х' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' | 'У' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        'Б' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b11110],
        'Г' => [0b11111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000],
        'Д' => [0b00110, 0b01010, 0b01010, 0b01010, 0b01010, 0b11111, 0b10001],
        'Ж' => [0b10101, 0b10101, 0b01110, 0b00100, 0b01110, 0b10101, 0b10101],
        'З' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
        'И' | 'Й' => [0b10001, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b10001],
        'Л' => [0b00111, 0b01001, 0b01001, 0b01001, 0b01001, 0b01001, 0b10001],
        'П' => [0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001],
        'Ф' => [0b00100, 0b01110, 0b10101, 0b10101, 0b01110, 0b00100, 0b00100],
        'Ц' => [0b10010, 0b10010, 0b10010, 0b10010, 0b10010, 0b11111, 0b00001],
        'Ч' => [0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b00001],
        'Ш' | 'Щ' => [0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b11111],
        'Ы' => [0b10001, 0b10001, 0b10001, 0b11101, 0b10011, 0b10011, 0b11101],
        'Ь' | 'Ъ' => [0b10000, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b11110],
        'Э' => [0b01110, 0b10001, 0b00001, 0b00111, 0b00001, 0b10001, 0b01110],
        'Ю' => [0b10010, 0b10101, 0b10101, 0b11101, 0b10101, 0b10101, 0b10010],
        'Я' => [0b01111, 0b10001, 0b10001, 0b01111, 0b00101, 0b01001, 0b10001],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00100, 0b00000, 0b00100],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        ' ' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
        _ => [0b11111, 0b10001, 0b10101, 0b10101, 0b10101, 0b10001, 0b11111],
   }
 }
fn draw_bubble_text(to: &mut Surface, cx: f32, cy: f32, chars: &[char], s: f32, al: u8) {
if chars.is_empty() { return; }
let col = (20, 20, 20, al);
let px = (1.55 * s).max(1.0);
let adv = 6.4 * px;
let total_w = chars.len() as f32 * adv - 1.4 * px;
let x0 = cx - total_w * 0.5;
let y0 = cy - 3.5 * px;
for (ci, &ch) in chars.iter().enumerate() {
let rows = glyph_5x7(ch);
let gx = x0 + ci as f32 * adv;
for (ry, row) in rows.iter().enumerate() {
for rx in 0..5 {
if (row >> (4 - rx)) & 1 != 0 {
fill_circle(to, gx + (rx as f32 + 0.5) * px, y0 + (ry as f32 + 0.5) * px, px * 0.62, col);
}
}
}
}
}
fn blend_px(to: &mut Surface, x: i32, y: i32, rgba: (u8, u8, u8, u8)) {
if x < 0 || y < 0 || x >= to.w || y >= to.h || rgba.3 == 0 { return; }
let idx = ((y * to.w + x) * 4) as usize;
let px = to.pixels_mut();
let a = rgba.3 as f32 / 255.0;
let inv = 1.0 - a;
px[idx] = (rgba.2 as f32 * a + px[idx] as f32 * inv) as u8;
px[idx + 1] = (rgba.1 as f32 * a + px[idx + 1] as f32 * inv) as u8;
px[idx + 2] = (rgba.0 as f32 * a + px[idx + 2] as f32 * inv) as u8;
px[idx + 3] = (255.0 * a + px[idx + 3] as f32 * inv) as u8;
}
fn fill_circle(to: &mut Surface, cx: f32, cy: f32, r: f32, rgba: (u8, u8, u8, u8)) {
fill_oval(to, cx, cy, r, r, rgba);
}
fn fill_oval(to: &mut Surface, cx: f32, cy: f32, rx: f32, ry: f32, rgba: (u8, u8, u8, u8)) {
if rx <= 0.1 || ry <= 0.1 { return; }
let x0 = (cx - rx - 1.0).floor() as i32;
let x1 = (cx + rx + 1.0).ceil() as i32;
let y0 = (cy - ry - 1.0).floor() as i32;
let y1 = (cy + ry + 1.0).ceil() as i32;
for y in y0..=y1 {
for x in x0..=x1 {
let dx = (x as f32 + 0.5 - cx) / rx;
let dy = (y as f32 + 0.5 - cy) / ry;
let d = (dx * dx + dy * dy).sqrt();
if d < 1.0 {
let cov = ((1.0 - d) * rx.min(ry)).min(1.0);
blend_px(to, x, y, (rgba.0, rgba.1, rgba.2, (rgba.3 as f32 * cov) as u8));
}
}
}
}
fn draw_line(to: &mut Surface, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, rgba: (u8, u8, u8, u8)) {
let steps = (x1 - x0).hypot(y1 - y0).ceil().max(1.0) as i32;
for i in 0..=steps {
let t = i as f32 / steps as f32;
fill_circle(to, x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, w * 0.5, rgba);
}
}
fn draw_heart(to: &mut Surface, cx: f32, cy: f32, r: f32, rgba: (u8, u8, u8, u8)) {
fill_circle(to, cx - r * 0.42, cy - r * 0.25, r * 0.52, rgba);
fill_circle(to, cx + r * 0.42, cy - r * 0.25, r * 0.52, rgba);
for i in 0..=10 {
let t = i as f32 / 10.0;
let w = r * 0.92 * (1.0 - t);
draw_line(to, cx - w, cy - r * 0.1 + t * r * 1.05, cx + w, cy - r * 0.1 + t * r * 1.05, 1.5, rgba);
}
}
fn draw_letter_z(to: &mut Surface, x: f32, y: f32, s: f32, al: u8) {
let col = (35, 35, 35, al);
draw_line(to, x - s, y - s, x + s, y - s, s * 0.35, col);
draw_line(to, x + s, y - s, x - s, y + s, s * 0.35, col);
draw_line(to, x - s, y + s, x + s, y + s, s * 0.35, col);
}
