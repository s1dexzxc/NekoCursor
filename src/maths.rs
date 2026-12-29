use std::f32::consts::PI as PI32;
use std::ops::{Add, Sub, Mul};
use rand::Rng;

pub const PI: f32 = PI32;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct V2 { pub x: f32, pub y: f32 }
impl V2 { pub const fn new(x: f32, y: f32) -> Self { Self { x, y } } }

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
impl V3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn length(self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
    pub fn unit(self) -> Self { let l = self.length().max(1e-6); self * (1.0 / l) }
    pub fn cross(a: Self, b: Self) -> Self { Self::new(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x) }
    pub fn mix(a: Self, b: Self, t: f32) -> Self { a + (b - a) * t }
}
impl Add for V3 { type Output = Self; fn add(self, b: Self) -> Self { Self::new(self.x + b.x, self.y + b.y, self.z + b.z) } }
impl Sub for V3 { type Output = Self; fn sub(self, b: Self) -> Self { Self::new(self.x - b.x, self.y - b.y, self.z - b.z) } }
impl Mul<f32> for V3 { type Output = Self; fn mul(self, k: f32) -> Self { Self::new(self.x * k, self.y * k, self.z * k) } }

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct V4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl V4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub const fn from_v3(v: V3, w: f32) -> Self { Self { x: v.x, y: v.y, z: v.z, w } }
}

pub fn sin(a: f32) -> f32 { a.sin() }
pub fn cos(a: f32) -> f32 { a.cos() }
pub fn abs(a: f32) -> f32 { a.abs() }
pub fn max(a: f32, b: f32) -> f32 { a.max(b) }
pub fn min(a: f32, b: f32) -> f32 { a.min(b) }
pub fn clamp(x: f32, a: f32, b: f32) -> f32 { x.max(a).min(b) }
pub fn clamp01(x: f32) -> f32 { clamp(x, 0.0, 1.0) }
pub fn smooth(x: f32) -> f32 { let t = clamp01(x); t * t * (3.0 - 2.0 * t) }
pub fn frac(x: f32) -> f32 { x - x.floor() }
pub fn wrap_angle(a: f32) -> f32 { let mut x = a % (2.0 * PI); if x > PI { x -= 2.0 * PI; } if x < -PI { x += 2.0 * PI; } x }
pub fn hypot32(a: f32, b: f32) -> f32 { a.hypot(b) }
pub fn hypot64(a: f64, b: f64) -> f64 { a.hypot(b) }
pub fn random(a: f64, b: f64) -> f64 { rand::thread_rng().gen_range(a..b) }

