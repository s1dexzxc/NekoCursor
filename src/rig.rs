use crate::maths::{abs, clamp01, cos, max, min, sin, V2, V3, V4, PI};
use crate::poses::{EyeMode, Pose};
use crate::style::{Accessory, Animal, Style};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Prim {
    pub a: V4,
    pub b: V4,
    pub sh: V4,
    pub up: V4,
    pub info: V4,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Uniforms {
    pub view: V4,
    pub head_c: V4,
    pub head_f: V4,
    pub head_l: V4,
    pub head_u: V4,
    pub fur: V4,
    pub fur2: V4,
    pub eye: V4,
    pub pupil: V4,
    pub outline: V4,
    pub line: V4,
    pub inner: V4,
    pub acc: V4,
    pub p1: V4,
    pub p2: V4,
    pub p3: V4,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug)]
enum Part {
    Body = 0, Neck = 1, Head = 2, Foreleg = 3, Forelow = 4, Hindleg = 5,
    Hindlow = 6, Paw = 7, Ear = 8, Tail = 9, Acc = 10, White = 11, Muzzle = 12, DarkLens = 13,
}

pub struct RigFrame {
    pub prims: Vec<Prim>,
    pub u: Uniforms,
    pub head: V2,
    pub ear_top: V2,
    pub paw: V2,
    pub bones: Vec<Vec<V2>>,
}

pub struct Rig {
    o: RigFrame,
    pose: Pose,
    ch: f32,
    sh: f32,
    cx: f32,
    sx: f32,
    cy: f32,
    sy: f32,
    rolling: bool,
    f: V3,
    l: V3,
    u: V3,
    hs: f32,
}

impl Rig {
    pub const CANVAS_W: f32 = 240.0;
    pub const CANVAS_H: f32 = 220.0;
    pub const ORIGIN_X: f32 = 120.0;
    pub const ORIGIN_Y: f32 = 58.0;
    const CAM_S: f32 = 0.42;
    const CAM_C: f32 = 0.9075;

    pub fn project_ground(x: f32, y: f32) -> V2 { V2::new(x, y * Self::CAM_S) }

    pub fn build(pose: Pose, s: &Style, heading: f32, eyes: EyeMode, spinner: f32, time: f32, shadow: f32) -> RigFrame {
        let mut r = Self {
            o: RigFrame {
                prims: Vec::with_capacity(80), u: Uniforms::default(),
                head: V2::default(), ear_top: V2::default(), paw: V2::default(), bones: Vec::new(),
            },
            pose, ch: cos(heading), sh: sin(heading),
            cx: cos(pose.roll_x), sx: sin(pose.roll_x),
            cy: cos(pose.roll_y), sy: sin(pose.roll_y),
            rolling: abs(pose.roll_x) > 0.01 || abs(pose.roll_y) > 0.01,
            f: V3::default(), l: V3::default(), u: V3::default(), hs: 1.0,
        };
        r.run(s, eyes, spinner, time, shadow);
        r.o
    }

    fn rot(&self, v: V3) -> V3 {
        if !self.rolling { return v; }
        let a = V3::new(v.x * self.cy + v.z * self.sy, v.y, -v.x * self.sy + v.z * self.cy);
        V3::new(a.x, a.y * self.cx - a.z * self.sx, a.y * self.sx + a.z * self.cx)
    }

    fn world(&self, mut q: V3) -> V3 {
        const PIVOT: f32 = 23.0;
        q.z -= PIVOT;
        q = self.rot(q);
        q.z += PIVOT;
        q.x *= 1.0 - self.pose.squash * 0.5;
        q.y *= 1.0 - self.pose.squash * 0.5;
        q.z = q.z * (1.0 + self.pose.squash) + self.pose.lift;
        V3::new(q.x * self.ch - q.y * self.sh, q.x * self.sh + q.y * self.ch, q.z)
    }

    fn view_dir(&self, d: V3) -> V3 {
        let q = self.rot(d);
        let w = V3::new(q.x * self.ch - q.y * self.sh, q.x * self.sh + q.y * self.ch, q.z);
        V3::new(w.x, w.y * Self::CAM_S + w.z * Self::CAM_C, -w.y * Self::CAM_C + w.z * Self::CAM_S)
    }

    fn proj(w: V3) -> V3 {
        V3::new(w.x + Self::ORIGIN_X, w.y * Self::CAM_S + w.z * Self::CAM_C + Self::ORIGIN_Y, -w.y * Self::CAM_C + w.z * Self::CAM_S)
    }

    fn ground(w: V3) -> V2 {
        V2::new(w.x + w.z * 0.24 + Self::ORIGIN_X, (w.y - w.z * 0.02) * Self::CAM_S + Self::ORIGIN_Y - 1.0)
    }

    fn flat(&self, p: V3) -> V2 { let q = Self::proj(self.world(p)); V2::new(q.x, q.y) }
    fn h(&self, f: f32, l: f32, u: f32) -> V3 { self.pose.head + (self.f * f + self.l * l + self.u * u) * self.hs }

    fn add(&mut self, a: V3, ra: f32, b: V3, rb: f32, part: Part, k: f32, up: Option<V3>, t0: f32, t1: f32, side: f32) {
        let (wa, wb) = (self.world(a), self.world(b));
        let (ga, gb) = (Self::ground(wa), Self::ground(wb));
        self.o.prims.push(Prim {
            a: V4::from_v3(Self::proj(wa), ra),
            b: V4::from_v3(Self::proj(wb), rb),
            sh: V4::new(ga.x, ga.y, gb.x, gb.y),
            up: V4::from_v3(self.view_dir(up.unwrap_or(V3::new(0.0, 0.0, 1.0))), k),
            info: V4::new(part as u32 as f32, t0, t1, side),
        });
    }

    fn leg(&mut self, root: V3, paw: V3, front: bool) {
        let knee = V3::mix(root, paw, 0.52) + V3::new(if front { -2.0 } else { 4.0 }, 0.0, 0.0);
        let foot = paw + V3::new(3.2, 0.0, 0.0);
        self.add(root, if front { 8.0 } else { 9.4 }, knee, 6.7, if front { Part::Foreleg } else { Part::Hindleg }, 6.0, None, 0.0, 0.5, 0.0);
        self.add(knee, 6.7, paw, 6.0, if front { Part::Forelow } else { Part::Hindlow }, 4.0, None, 0.5, 1.0, 0.0);
        self.add(paw, 6.2, foot, 6.0, Part::Paw, 2.0, None, 0.0, 1.0, 0.0);
        self.o.bones.push(vec![self.flat(root), self.flat(knee), self.flat(paw), self.flat(foot)]);
    }

    fn run(&mut self, s: &Style, eyes: EyeMode, spinner: f32, time: f32, shadow: f32) {
        let axis = (self.pose.chest - self.pose.hip).unit();
        let dorsal = (V3::new(-axis.z, 0.0, axis.x) + V3::new(0.0, 0.0, 0.001)).unit();
        let (hr, cr) = (self.pose.hip_r * s.chub, self.pose.chest_r * s.chub);
        self.add(self.pose.hip, hr, self.pose.chest, cr, Part::Body, 0.0, Some(dorsal), 0.0, 1.0, 0.0);

        let (cyaw, syaw) = (cos(self.pose.head_yaw), sin(self.pose.head_yaw));
        let (cp, sp) = (cos(self.pose.head_pitch), sin(self.pose.head_pitch));
        let (cr2, sr) = (cos(self.pose.head_roll), sin(self.pose.head_roll));
        self.f = V3::new(cyaw * cp, syaw * cp, sp);
        let l0 = V3::new(-syaw, cyaw, 0.0);
        let u0 = V3::cross(self.f, l0);
        self.l = l0 * cr2 + u0 * sr;
        self.u = u0 * cr2 - l0 * sr;
        self.hs = s.head * 1.1;

        let neck_end = V3::mix(self.pose.chest, self.pose.head, 0.6);
        self.add(self.pose.chest, cr * 0.92, neck_end, 13.0 * self.hs, Part::Neck, 9.0, Some(dorsal), 0.0, 1.0, 0.0);
        let r = 19.0 * self.hs;
        self.add(self.h(-1.5, 0.0, 2.0), 18.0 * self.hs, self.h(3.0, 0.0, -3.0), 16.0 * self.hs, Part::Head, 8.0, Some(self.u), 0.0, 1.0, 0.0);

        let fox = s.animal == Animal::Fox;
        if fox || s.animal == Animal::Dog {
            self.add(self.h(8.0, 0.0, -6.0), 10.0 * self.hs, self.h(if fox { 23.0 } else { 19.0 }, 0.0, -7.0), (if fox { 3.2 } else { 7.0 }) * self.hs, Part::Muzzle, 5.0, Some(self.u), 0.0, 1.0, 0.0);
        }
        if s.animal == Animal::Bear {
            self.add(self.h(8.0, 0.0, -6.0), 9.0 * self.hs, self.h(15.0, 0.0, -6.0), 7.0 * self.hs, Part::Muzzle, 3.0, Some(self.u), 0.0, 1.0, 0.0);
        }

        let (e, back) = (s.ears, self.pose.ear_back);
        for side in [1.0f32, -1.0] {
            match s.animal {
                Animal::Bunny => {
                    let flop = 0.12 + back * 0.7;
                    let mid = self.h(-3.0 - 18.0 * flop, side * 9.0, 12.0 + 22.0 * e);
                    let tip = self.h(-4.0 - 46.0 * flop, side * (11.0 + 6.0 * flop), 10.0 + 46.0 * e * (1.0 - flop * 0.5));
                    self.add(self.h(-1.0, side * 7.0, 11.0), 6.0, mid, 7.2, Part::Ear, 5.0, Some(self.f), 0.0, 0.5, side);
                    self.add(mid, 7.2, tip, 3.6, Part::Ear, 3.0, Some(self.f), 0.5, 1.0, side);
                }
                Animal::Bear => {
                    self.add(self.h(-2.0, side * 12.0, 12.0), 7.0 * e, self.h(-3.0 - 4.0 * back, side * 14.0, 17.0), 7.0 * e, Part::Ear, 2.0, Some(self.f), 0.0, 1.0, side);
                }
                Animal::Dog => {
                    let mid = self.h(-3.0 - 6.0 * back, side * 20.0, 6.0);
                    self.add(self.h(-2.0, side * 13.0, 12.0), 6.0, mid, 7.5 * e, Part::Ear, 3.0, Some(self.f), 0.0, 0.5, side);
                    self.add(mid, 7.5 * e, self.h(-2.0 - 12.0 * back, side * 21.0, 6.0 - 15.0 * e), 6.0 * e, Part::Ear, 2.0, Some(self.f), 0.5, 1.0, side);
                }
                _ => {
                    let tall = (24.0 - 6.0 * back) * e * (1.0 - self.pose.tuck * 0.55);
                    let mid = self.h(-2.5 - 4.0 * back, side * (11.0 + 2.0 * back), 9.0 + tall * 0.5);
                    let tip = self.h(-4.0 - 11.0 * back, side * (13.0 + 6.0 * back), 9.0 + tall);
                    self.add(self.h(-2.0, side * 9.0, 7.0), 10.5, mid, 6.9, Part::Ear, 6.0, Some(self.f), 0.0, 0.5, side);
                    self.add(mid, 6.9, tip, 1.5 + self.pose.tuck * 3.0, Part::Ear, 5.0, Some(self.f), 0.5, 1.0, side);
                }
            }
        }

        self.leg(self.pose.chest + V3::new(0.0, 6.0, -3.0), self.pose.fl, true);
        self.leg(self.pose.chest + V3::new(0.0, -6.0, -3.0), self.pose.fr, true);
        self.leg(self.pose.hip + V3::new(-1.0, 7.0, -3.0), self.pose.hl, false);
        self.leg(self.pose.hip + V3::new(-1.0, -7.0, -3.0), self.pose.hr, false);

        let mut tp = self.pose.hip + self.pose.tail_base;
        let (mut el, mut sd) = (self.pose.tail_up, self.pose.tail_side);
        let mut tail = vec![self.flat(self.pose.hip), self.flat(tp)];
        if s.animal == Animal::Bunny || s.animal == Animal::Bear {
            let n = self.pose.hip + V3::new(-hr * 0.95, 0.0, 4.0);
            self.add(n, 7.0 * s.tail, n + V3::new(-1.0, 0.0, 1.0), 7.0 * s.tail, if s.animal == Animal::Bunny { Part::White } else { Part::Tail }, 1.0, None, 0.0, 1.0, 0.0);
        } else {
            const N: usize = 18;
            let seg = 60.0 * s.tail * (1.0 - self.pose.tuck * 0.55) / N as f32;
            let rad = |t: f32| 5.2 - 2.2 * t + (s.fluff - 1.0) * 4.2 * sin(PI * min(1.0, 0.12 + t * 0.86)) + if t == 0.0 { 0.8 } else { 0.0 };
            for i in 0..N {
                let mut q = tp + V3::new(-cos(el) * cos(sd), cos(el) * sin(sd), sin(el)) * seg;
                if !self.rolling { q.z = max(q.z, 4.5); }
                let (t0, t1) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
                self.add(tp, rad(t0), q, rad(t1), Part::Tail, if i == 0 { 7.0 } else { 1.5 }, Some(V3::new(-1.0, 0.0, 0.0)), t0, t1, 0.0);
                tp = q; tail.push(self.flat(q));
                let w = i as f32 / (N - 1) as f32;
                let share = 7.0 / N as f32 * (0.55 + 0.9 * w);
                el += self.pose.tail_curl * 1.16 * share;
                sd += (self.pose.tail_side_curl + self.pose.tail_wave * sin(time * 3.2 - w * 3.4)) * share;
            }
        }

        match s.accessory {
            Accessory::Collar | Accessory::Bow => {
                let n = V3::mix(self.pose.chest, self.pose.head, 0.42);
                let f = (self.pose.head - self.pose.chest).unit();
                let fw = (V3::new(f.z, 0.0, -f.x) + V3::new(0.001, 0.0, 0.0)).unit();
                let r_acc = 12.6 * max(s.chub, self.hs);
                let mut prev = n + fw * (r_acc * 0.9);
                for i in 1..=10 {
                    let a = i as f32 / 10.0 * 2.0 * PI;
                    let q = n + (fw * (cos(a) * 0.9) + V3::new(0.0, 1.0, 0.0) * sin(a)) * r_acc;
                    self.add(prev, 2.6, q, 2.6, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                    prev = q;
                }
                let c = n + fw * (r_acc + 2.5) - f;
                if s.accessory == Accessory::Collar {
                    self.add(c - f * 2.5, 4.0, c - f * 3.0, 4.0, Part::White, 0.0, None, 0.0, 1.0, 0.0);
                } else {
                    for y in [1.0f32, -1.0] {
                        self.add(c + V3::new(0.0, y, 0.0), 1.6, c + V3::new(0.0, y * 8.5, 0.0) + f * 0.5, 5.0, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                    }
                    self.add(c + fw * 2.0, 2.6, c + fw * 2.0, 2.5, Part::White, 0.0, None, 0.0, 1.0, 0.0);
                }
            }
            Accessory::Santa => {
                let tilt = sin(time * 2.0) * 2.0;
                let mut prev = self.h(1.0, 12.5, 14.5);
                for i in 1..=10 {
                    let a = i as f32 / 10.0 * 2.0 * PI;
                    let q = self.h(1.0 + 10.0 * -sin(a), 12.5 * cos(a), 14.5);
                    self.add(prev, 3.6, q, 3.6, Part::White, 0.0, None, 0.0, 1.0, 0.0);
                    prev = q;
                }
                self.add(self.h(0.0, 0.0, 17.0), 11.5, self.h(-5.0, 4.0, 33.0), 5.5, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                self.add(self.h(-5.0, 4.0, 33.0), 5.5, self.h(-12.0, 14.0 + tilt, 34.0), 2.6, Part::Acc, 1.0, None, 0.0, 1.0, 0.0);
                self.add(self.h(-13.0, 18.0 + tilt, 30.0), 4.8, self.h(-13.0, 18.0 + tilt, 30.1), 4.8, Part::White, 0.0, None, 0.0, 1.0, 0.0);
            }
            Accessory::Crown => {
                let mut prev = self.h(2.0, 8.2, 16.5);
                for i in 1..=8 {
                    let a = i as f32 / 8.0 * 2.0 * PI;
                    let q = self.h(2.0 + 7.5 * -sin(a), 8.2 * cos(a), 16.5);
                    self.add(prev, 2.3, q, 2.3, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                    prev = q;
                }
                for (f_off, l_off, h_top) in [(6.5, 0.0, 26.5), (1.0, 7.2, 25.0), (1.0, -7.2, 25.0), (-4.0, 0.0, 24.5)] {
                    self.add(self.h(f_off * 0.7, l_off * 0.85, 17.0), 2.5, self.h(f_off, l_off, h_top), 1.3, Part::Acc, 0.5, None, 0.0, 1.0, 0.0);
                    self.add(self.h(f_off, l_off, h_top + 1.0), 1.6, self.h(f_off, l_off, h_top + 1.1), 1.6, Part::White, 0.0, None, 0.0, 1.0, 0.0);
                }
            }
            Accessory::Glasses => {
                // Bridge + temples + dark lenses
                self.add(self.h(17.5, -2.5, 0.5), 1.5, self.h(17.5, 2.5, 0.5), 1.5, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                for side in [-1.0f32, 1.0] {
                    self.add(self.h(17.0, side * 5.0, 0.5), 4.8, self.h(16.5, side * 10.5, 0.2), 4.6, Part::Acc, 2.0, None, 0.0, 1.0, side);
                    self.add(self.h(18.0, side * 5.3, 0.5), 3.7, self.h(17.5, side * 10.2, 0.2), 3.5, Part::DarkLens, 2.0, None, 0.0, 1.0, side);
                    self.add(self.h(15.0, side * 13.0, 1.0), 1.3, self.h(2.0, side * 15.5, 2.5), 1.3, Part::Acc, 0.0, None, 0.0, 1.0, side);
                }
            }
            Accessory::Halo => {
                let bob = sin(time * 3.0) * 1.4;
                let mut prev = self.h(0.0, 10.0, 27.0 + bob);
                for i in 1..=12 {
                    let a = i as f32 / 12.0 * 2.0 * PI;
                    let q = self.h(10.0 * -sin(a), 10.0 * cos(a), 27.0 + bob);
                    self.add(prev, 1.8, q, 1.8, Part::Acc, 0.0, None, 0.0, 1.0, 0.0);
                    prev = q;
                }
            }
            Accessory::None => {}
        }

        let hc = Self::proj(self.world(self.h(1.2, 0.0, 0.0)));
        let fur = Style::vec(&s.fur);
        let lum = fur.x * 0.3 + fur.y * 0.59 + fur.z * 0.11;
        let line_c = |x: f32| if lum < 0.25 { x + (1.0 - x) * 0.26 } else { x * 0.72 };

        self.o.u.head_c = V4::from_v3(hc, r);
        self.o.u.head_f = V4::from_v3(self.view_dir(self.f), 0.0);
        self.o.u.head_l = V4::from_v3(self.view_dir(self.l), 0.0);
        self.o.u.head_u = V4::from_v3(self.view_dir(self.u), 0.0);
        self.o.u.fur = fur;
        self.o.u.fur2 = Style::vec(&s.fur2);
        self.o.u.eye = Style::vec(&s.eye);
        self.o.u.pupil = Style::vec(&s.pupil);
        self.o.u.outline = Style::vec(&s.outline);
        self.o.u.inner = Style::vec(&s.inner);
        self.o.u.acc = Style::vec(&s.accessory_color);
        self.o.u.line = V4::new(line_c(fur.x), line_c(fur.y), line_c(fur.z), 1.0);
        self.o.u.p1 = V4::new(s.pattern as u32 as f32, 3.4 * s.outline_width, eyes as u32 as f32, self.pose.eye_open);
        self.o.u.p2 = V4::new(self.pose.mouth, spinner, if s.nose { 1.0 } else { 0.0 }, s.eye_size);
        self.o.u.p3 = V4::new(0.17 * shadow, s.pupil_size, s.animal as u32 as f32, 0.0);
        self.o.u.view.z = self.o.prims.len() as f32;
        self.o.u.view.w = time;

        self.o.head = V2::new(hc.x, hc.y);
        self.o.ear_top = V2::new(hc.x, max(self.flat(self.h(-4.0, 13.0, 38.0)).y, self.flat(self.h(-4.0, -13.0, 38.0)).y));
        self.o.paw = self.flat(V3::mix(self.pose.fl, self.pose.fr, clamp01((self.pose.fr.x - self.pose.fl.x) / 12.0 + 0.5)) + V3::new(5.0, 0.0, -4.0));
        self.o.bones.push(tail);
        self.o.bones.push(vec![self.flat(self.pose.hip), self.flat(V3::mix(self.pose.hip, self.pose.chest, 0.5)), self.flat(self.pose.chest), self.flat(neck_end), self.flat(self.pose.head)]);
        self.o.bones.push(vec![self.flat(self.pose.head), self.flat(self.h(-2.0, 9.0, 14.0)), self.flat(self.h(-4.0, 13.0, 36.0))]);
        self.o.bones.push(vec![self.flat(self.pose.head), self.flat(self.h(-2.0, -9.0, 14.0)), self.flat(self.h(-4.0, -13.0, 36.0))]);
    }
}
