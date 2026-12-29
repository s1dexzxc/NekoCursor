use serde::{Deserialize, Serialize};
use crate::maths::{abs, cos, frac, min, random, sin, smooth, V3, PI};
use crate::poses::Pose;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Plaything { None, Any, Yarn, Mouse, Feather, Fish }

impl Plaything {
    pub const ALL: [Plaything; 6] = [Self::None, Self::Any, Self::Yarn, Self::Mouse, Self::Feather, Self::Fish];
    pub const REAL: [Plaything; 4] = [Self::Yarn, Self::Mouse, Self::Feather, Self::Fish];

    pub fn label(self) -> &'static str {
        match self { Self::None => "None", Self::Any => "Surprise", Self::Yarn => "Yarn", Self::Mouse => "Mouse", Self::Feather => "Feather", Self::Fish => "Fish" }
    }
    pub fn pick(self) -> Self {
        match self {
            Self::Any => Self::REAL[(random(0.0, 4.0) as usize).min(3)],
            Self::None => Self::Yarn,
            other => other,
        }
    }
    pub fn at(self, t: f32) -> (V3, f32, bool) {
        match self {
            Self::Mouse => {
                let u = t % 5.6;
                let g = 2.0 * PI * smooth(u / 2.8);
                let mut p = V3::new(48.0 + 7.0 * sin(2.0 * g), 22.0 * sin(g), 5.0);
                let back = u < 2.8 && cos(g) < 0.0;
                let mut turn = 0.0;
                if u > 3.1 && u < 4.6 { p.y = sin(t * 42.0) * 0.7; turn = sin(t * 31.0) * 0.05; }
                (p, turn, back)
            }
            Self::Feather => {
                let p = V3::new(37.0 + 3.0 * sin(t * 2.3), 15.0 * sin(t * 1.9), 47.0 + 9.0 * sin(t * 3.1));
                let turn = 0.45 * sin(t * 1.9 + 1.2) + 0.12 * sin(t * 9.0);
                (p, turn, false)
            }
            Self::Fish => {
                let u = t % 6.4;
                let floor = V3::new(42.0, 0.0, 6.0);
                let held = V3::new(-1.0, 0.0, 53.0);
                if u < 2.1 {
                    let q = frac(u / 0.7);
                    let hop = 4.0 * q * (1.0 - q);
                    (floor + V3::new(0.0, 0.0, 13.0 * hop), sin(q * 2.0 * PI) * 0.5, false)
                } else if u < 5.4 {
                    let k = smooth((u - 2.1) / 0.4);
                    let p = V3::mix(floor, held, k) + V3::new(0.0, sin(t * 15.0) * 0.8 * k, sin(t * 15.0) * 1.2 * k + 10.0 * sin(k * PI));
                    (p, k * (0.25 + sin(t * 15.0) * 0.09), false)
                } else {
                    let k = smooth((u - 5.4) / 0.5);
                    let p = V3::mix(held, floor, k) + V3::new(0.0, 0.0, 10.0 * sin(k * PI));
                    (p, (1.0 - k) * 0.25, false)
                }
            }
            _ => {
                let (a, q, high) = bat(t);
                let e = 1.0 - (1.0 - q) * (1.0 - q);
                let p = V3::new(42.0, a * 12.0 * (1.0 - 2.0 * e), 8.5 + (if high { 34.0 } else { 4.0 }) * 4.0 * q * (1.0 - q));
                (p, -p.y / 8.5, false)
            }
        }
    }
    pub fn pose(self, p: &mut Pose, t: f32) {
        let (spot, _, _) = self.at(t);
        let (y, z) = (spot.y, spot.z);
        p.tail_base = V3::new(-13.0, 0.0, -4.0);
        p.tail_up = 0.35; p.tail_curl = 0.1; p.tail_side = sin(t * 5.0) * 0.6; p.tail_side_curl = sin(t * 5.0 - 0.9) * 0.12;
        match self {
            Self::Mouse => {
                let u = t % 5.6;
                p.tail_base = V3::new(-11.0, 0.0, 5.0); p.tail_up = 1.0;
                if u < 2.8 {
                    let w = if u > 1.7 { 1.0 } else { 0.3 };
                    p.hip = V3::new(-15.0, sin(t * 17.0) * 2.6 * w, 33.0); p.chest = V3::new(9.0, 0.0, 20.0);
                    p.head = V3::new(20.0, y * 0.22, 35.0); p.head_pitch = -0.12; p.head_yaw = y * 0.034;
                    p.fl = V3::new(25.0, 6.0, 5.0); p.fr = V3::new(25.0, -6.0, 5.0); p.tail_side = sin(t * 9.0) * 0.5;
                } else if u < 3.1 {
                    p.lift = 15.0 * sin((u - 2.8) / 0.3 * PI); p.squash = 0.07;
                    p.hip = V3::new(-10.0, 0.0, 35.0); p.chest = V3::new(15.0, 0.0, 33.0); p.head = V3::new(28.0, 0.0, 49.0);
                    p.head_pitch = -0.25; p.fl = V3::new(36.0, 6.0, 20.0); p.fr = V3::new(36.0, -6.0, 20.0);
                } else if u < 4.6 {
                    let b = sin(t * 12.0) * 1.3;
                    p.hip = V3::new(-13.0, 0.0, 36.0); p.chest = V3::new(15.0, 0.0, 21.0); p.head = V3::new(25.0, 0.0, 38.0 + b);
                    p.head_pitch = -0.3 + b * 0.04; p.head_roll = sin(t * 6.0) * 0.12;
                    p.fl = V3::new(42.0, 6.0, 7.0); p.fr = V3::new(42.0, -6.0, 7.0);
                    p.squash = if u < 3.25 { -0.1 } else { 0.0 }; p.tail_side = sin(t * 11.0) * 0.5;
                } else {
                    p.hip = V3::new(-14.0, 0.0, 28.0); p.chest = V3::new(6.0, 0.0, 29.0); p.head = V3::new(17.0, 0.0, 51.0);
                    p.head_roll = 0.2; p.head_pitch = -0.1; p.fl = V3::new(24.0, 7.0, 5.0); p.fr = V3::new(20.0, -7.0, 5.0);
                }
            }
            Self::Feather => {
                let c = t / 0.7; let q = frac(c); let jump = (c as i32) % 4 == 3; let left = y > 0.0;
                p.hip = V3::new(-9.0, 0.0, 18.0); p.chest = V3::new(3.0, 0.0, 38.0); p.head = V3::new(9.0, y * 0.18, 63.0);
                p.hip_r = 18.0; p.chest_r = 14.0;
                p.fl = V3::new(13.0, 6.0, 5.0); p.fr = V3::new(13.0, -6.0, 5.0); p.hl = V3::new(3.0, 11.0, 5.0); p.hr = V3::new(3.0, -11.0, 5.0);
                p.head_yaw = y * 0.03; p.head_pitch = 0.1 + (z - 47.0) * 0.02; p.head_roll = y * 0.01;
                if jump && q < 0.6 {
                    let k = sin(q / 0.6 * PI);
                    p.lift = 9.0 * k; p.hip.z += 8.0 * k; p.squash = 0.06 * k;
                    p.fl = V3::new(31.0, y + 5.0, z - 8.0); p.fr = V3::new(31.0, y - 5.0, z - 8.0);
                } else {
                    let to = if q < 0.45 { V3::new(30.0, y, z - 6.0 + 6.0 * cos(q / 0.45 * PI)) } else { V3::new(23.0, if left { 8.0 } else { -8.0 }, 27.0) };
                    if left { p.fl = to; } else { p.fr = to; }
                }
            }
            Self::Fish => {
                let u = t % 6.4;
                if u < 2.1 {
                    let q = frac(u / 0.7); let left = ((u / 0.7) as i32) % 2 == 0;
                    crouch(p); p.head.z += (z - 6.0) * 0.35; p.head_pitch = -0.3 + (z - 6.0) * 0.025;
                    let paw = if q < 0.25 { V3::new(38.0, if left { 3.0 } else { -3.0 }, 9.0) } else { V3::new(28.0, if left { 7.0 } else { -7.0 }, 5.0 + 14.0 * smooth((q - 0.6) / 0.3)) };
                    if left { p.fl = paw; } else { p.fr = paw; }
                } else if u < 5.4 {
                    let k = sin(t * 15.0) * 6.0;
                    p.roll_x = PI * 0.92; p.lift = 2.0;
                    p.hip = V3::new(-16.0, 0.0, 33.0); p.chest = V3::new(12.0, 0.0, 34.0); p.head = V3::new(31.0, 0.0, 33.0);
                    p.head_pitch = -0.6; p.head_yaw = 0.3;
                    p.fl = V3::new(13.0, 9.0, -4.0); p.fr = V3::new(13.0, -9.0, -4.0);
                    p.hl = V3::new(-15.0 + k, 7.0, -2.0); p.hr = V3::new(-15.0 - k, -7.0, -2.0);
                    p.tail_up = 0.0; p.tail_curl = 0.03; p.tail_base = V3::new(-13.0, 0.0, 0.0);
                } else { crouch(p); }
            }
            _ => {
                let (a, q, high) = bat(t);
                crouch(p); p.head.y = y * 0.3; p.head_yaw = y * 0.035; p.head_roll = -y * 0.008;
                if high { p.head.z += (z - 8.0) * 0.3; p.head_pitch += (z - 8.0) * 0.022; }
                let hit = V3::new(36.0, a * (12.0 - 10.0 * min(1.0, q / 0.25)), 11.0);
                let wait = V3::new(30.0, -a * 13.0, 7.0 + 11.0 * smooth((q - 0.45) / 0.3));
                if q < 0.35 { if a > 0.0 { p.fl = hit; } else { p.fr = hit; } }
                if q > 0.45 { if a > 0.0 { p.fr = wait; } else { p.fl = wait; } }
            }
        }
    }
    pub fn happy(self, t: f32) -> bool {
        match self {
            Self::Mouse => { let u = t % 5.6; u > 3.2 && u < 4.6 }
            Self::Fish => { let u = t % 6.4; u > 2.6 && u < 5.3 }
            _ => false,
        }
    }
}

fn bat(t: f32) -> (f32, f32, bool) {
    let c = t / 0.75; let n = c as i32;
    (if n % 2 == 0 { 1.0 } else { -1.0 }, frac(c), n % 5 == 4)
}
fn crouch(p: &mut Pose) {
    p.hip = V3::new(-11.0, 0.0, 18.0); p.chest = V3::new(6.0, 0.0, 30.0); p.head = V3::new(17.0, 0.0, 50.0);
    p.hip_r = 18.0; p.chest_r = 14.0; p.head_pitch = -0.22;
    p.fl = V3::new(19.0, 7.0, 5.0); p.fr = V3::new(19.0, -7.0, 5.0); p.hl = V3::new(-1.0, 11.0, 5.0); p.hr = V3::new(-1.0, -11.0, 5.0);
}
