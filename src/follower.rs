use crate::maths::{abs, clamp, cos, hypot64, random, sin, wrap_angle, PI};
use crate::poses::{Act, Animator};
use crate::rig::Rig;
use crate::toys::Plaything;

#[derive(Clone, Copy, Debug, Default)]
pub struct P2 { pub x: f64, pub y: f64 }
impl P2 { pub const fn new(x: f64, y: f64) -> Self { Self { x, y } } }

#[derive(Clone, Copy, Debug, Default)]
pub struct MouseSample {
    pub p: P2,
    pub left: bool,
    pub right: bool,
    pub other: bool,
    pub left_clicks: i32,
    pub right_clicks: i32,
    pub other_clicks: i32,
    pub scroll: f64,
    pub volume: Option<f32>,
    pub busy: bool,
    pub small: bool,
    pub typed: bool,
}

pub struct Follower {
    pub anim: Animator,
    pub pos: P2,
    pub size: f64,
    pub allow_sleep: bool,
    pub toy: Plaything,
    pub calm: f64,
    pub play_from: f64,
    pub play_for: f64,
    pub shrink: f64,
    pub idle: f64,
    pub gap: f64,
    pub cue: Option<Act>,
    last: Option<P2>,
    trail: Option<P2>,
    down_at: Option<P2>,
    velocity: f64,
    scroll_idle: f64,
    dir_x: f64,
    run_x: f64,
    run_start: f64,
    clock: f64,
    cooldown: f64,
    next_stretch: f64,
    wanted: f32,
    dragging: bool,
    reversals: Vec<(f64, f64)>,
}

impl Default for Follower {
    fn default() -> Self {
        Self {
            anim: Animator::default(), pos: P2::new(400.0, 400.0), size: 1.0,
            allow_sleep: true, toy: Plaything::None, calm: 0.0, play_from: 12.0, play_for: 15.0,
            shrink: 1.0, idle: 0.0, gap: 0.0, cue: None, last: None, trail: None, down_at: None,
            velocity: 0.0, scroll_idle: 9.0, dir_x: 0.0, run_x: 0.0, run_start: 0.0,
            clock: 0.0, cooldown: 0.0, next_stretch: 14.0, wanted: -2.3, dragging: false,
            reversals: Vec::new(),
        }
    }
}

impl Follower {
    pub fn step(&mut self, dt: f64, m: MouseSample) {
        self.clock += dt;
        self.cooldown -= dt;
        self.cue = None;
        let from = self.last.unwrap_or(m.p);
        self.last = Some(m.p);
        let dx = m.p.x - from.x;
        let moved = hypot64(dx, m.p.y - from.y);
        let was_idle = self.idle;
        if moved > 0.5 || m.left_clicks + m.right_clicks + m.other_clicks > 0 || m.scroll != 0.0 {
            self.idle = 0.0;
        } else {
            self.idle += dt;
        }
        if self.idle < was_idle { self.next_stretch = random(12.0, 17.0); }
        if self.idle == 0.0 || m.typed {
            if self.calm > 0.0 {
                self.play_from = random(11.0, 14.0);
                self.play_for = random(14.0, 20.0);
            }
            self.calm = 0.0;
        } else {
            self.calm += dt;
        }
        self.shrink += ((if m.small { 0.62 } else { 1.0 }) - self.shrink) * (1.0 - (-12.0 * dt).exp());
        let k = self.size * self.shrink;
        let act = self.anim.act;

        if dx != 0.0 {
            if dx * self.dir_x < 0.0 {
                if self.run_x.abs() > 14.0 && self.clock - self.run_start < 0.6 {
                    self.reversals.push((self.clock, self.run_x.abs() / (self.clock - self.run_start).max(0.01)));
                }
                self.run_x = 0.0;
                self.run_start = self.clock;
            }
            if self.run_x == 0.0 { self.run_start = self.clock - dt; }
            self.run_x += dx;
            self.dir_x = dx;
        }
        self.reversals.retain(|r| self.clock - r.0 <= 1.3);
        let mut shake = None;
        if self.reversals.len() >= 5 && self.cooldown <= 0.0 && !m.left {
            let avg = self.reversals.iter().map(|r| r.1).sum::<f64>() / self.reversals.len() as f64;
            shake = Some(if avg > 1100.0 { Act::Fall } else { Act::Purr });
            self.reversals.clear();
            self.cooldown = 3.0;
        }

        let to = P2::new(m.p.x - self.pos.x, m.p.y - self.pos.y);
        let dist = hypot64(to.x, to.y);
        let mut tail = self.trail.unwrap_or(m.p);
        let (px, py) = (m.p.x - tail.x, m.p.y - tail.y);
        let leash = hypot64(px, py);
        let reach_leash = 12.0 * k;
        if leash > reach_leash {
            tail = P2::new(m.p.x - px / leash * reach_leash, m.p.y - py / leash * reach_leash);
            self.wanted = (py / 0.62).atan2(px) as f32;
        } else if self.idle > 0.35 && !m.left && act != Act::Fall && act != Act::Purr {
            self.wanted = if cos(self.wanted) <= 0.0 { -2.35 } else { -0.8 };
        }
        self.trail = Some(tail);

        let locked = (act == Act::Fall || act == Act::Purr) && !self.anim.finished();
        if !locked {
            let mut turn = wrap_angle(self.wanted - self.anim.heading);
            if abs(turn) > 2.2 && sin(self.wanted) < 0.4 && sin(self.anim.heading + turn / 2.0) > 0.1 {
                turn -= if turn > 0.0 { 2.0 * PI } else { -2.0 * PI };
            }
            let max_turn = dt as f32 * 15.0;
            let now = clamp(turn * (1.0 - (-18.0 * dt as f32).exp()), -max_turn, max_turn);
            self.anim.heading = wrap_angle(self.anim.heading + now);
            self.anim.turn_rate += (now / dt as f32 - self.anim.turn_rate) * (1.0 - (-20.0 * dt as f32).exp());
        } else {
            self.anim.turn_rate = 0.0;
        }

        let g = Rig::project_ground(cos(self.anim.heading) * 33.0, sin(self.anim.heading) * 33.0);
        let (ex, ey) = (m.p.x - g.x as f64 * k - self.pos.x, m.p.y - (g.y as f64 * k - 1.0) - self.pos.y);
        let err = hypot64(ex, ey);
        let mut speed = 0.0;
        self.gap = dist;
        let pull_in = if locked { (1.0 - 90.0 / err.max(1.0)).max(0.0) } else { 1.0 };
        if pull_in > 0.0 {
            let f = (1.0 - (-(if m.left { 22.0 } else { 11.0 }) * dt).exp()) * pull_in;
            self.pos.x += ex * f;
            self.pos.y += ey * f;
            speed = err * f / dt;
        }
        let unit = speed / k;
        let push = (unit - self.velocity) * (1.0 - (-9.0 * dt).exp());
        self.velocity += push;
        self.anim.push = clamp((push / dt) as f32 / 2200.0, -1.0, 1.0);

        self.anim.held = m.left || m.right || m.other;
        if m.left_clicks > 0 { self.down_at = Some(m.p); }
        if !m.left { self.down_at = None; self.dragging = false; }
        else if let Some(d) = self.down_at { if hypot64(m.p.x - d.x, m.p.y - d.y) > 6.0 { self.dragging = true; } }
        self.scroll_idle = if m.scroll != 0.0 { 0.0 } else { self.scroll_idle + dt };
        let moving = unit > 26.0 || err > 9.0 * k;

        if let Some(s) = shake {
            if s == Act::Fall {
                self.anim.heading = if cos(self.anim.heading) <= 0.0 { -2.75 } else { -0.4 };
                self.wanted = self.anim.heading;
            }
            self.anim.play(s, true);
            self.cue = Some(s);
        } else if m.left_clicks > 0 {
            self.anim.play(Act::LeftPaw, true); self.cue = Some(Act::LeftPaw);
        } else if m.right_clicks > 0 {
            self.anim.play(Act::RightPaw, true); self.cue = Some(Act::RightPaw);
        } else if m.other_clicks > 0 {
            self.anim.play(Act::BothPaws, true); self.cue = Some(Act::BothPaws);
        } else if self.dragging {
            self.anim.play(Act::Drag, false);
        } else if let Some(v) = m.volume {
            self.anim.loudness = v;
            let again = act == Act::Meow;
            self.anim.play(Act::Meow, true);
            self.cue = Some(Act::Meow);
            if again { self.anim.step(0.13); }
        } else if act.duration().is_some() && !self.anim.finished() && !(moving && (act == Act::Stretch || act == Act::Wake) && dist > 70.0 * k) {
        } else if self.scroll_idle < 0.32 && (m.scroll.abs() > 0.0 || act == Act::Roll) {
            if act != Act::Roll { self.cue = Some(Act::Roll); }
            self.anim.play(Act::Roll, false);
        } else if moving {
            if act == Act::Sleep && self.anim.t > 3.0 && dist < 90.0 * k { self.anim.play(Act::Wake, false); }
            else { self.anim.play(if unit > if act == Act::Run { 190.0 } else { 260.0 } { Act::Run } else { Act::Walk }, false); }
        } else if m.busy {
            self.anim.play(Act::Loading, false);
        } else if act == Act::Sleep && self.idle < 0.1 {
            self.anim.play(Act::Wake, false);
        } else if self.idle > if self.toy == Plaything::None { 40.0 } else { 80.0 } && self.allow_sleep {
            self.anim.play(Act::Sleep, false);
        } else if self.toy != Plaything::None && self.calm > self.play_from {
            self.anim.toys = self.toy;
            if self.calm < self.play_from + self.play_for { self.anim.play(Act::Play, false); }
            else { self.play_from = self.calm + random(8.0, 14.0); self.play_for = random(14.0, 20.0); self.anim.play(Act::Sit, false); }
        } else if self.idle > 6.0 {
            if self.idle > self.next_stretch { self.next_stretch = self.idle + random(14.0, 24.0); self.anim.play(Act::Stretch, true); }
            else { self.anim.play(Act::Sit, false); }
        } else {
            self.anim.play(Act::Idle, false);
        }

        self.anim.gait = if self.anim.act == Act::Run { (unit / 120.0).max(2.0).min(3.4) as f32 } else { (unit / 55.0).max(1.1).min(2.6) as f32 };
        if m.scroll != 0.0 {
            self.anim.roll_speed = clamp(m.scroll.abs() as f32 * 1.1 + 4.0, 4.0, 16.0) * if m.scroll > 0.0 { -1.0 } else { 1.0 };
        }
        self.anim.step(dt as f32);
    }

    pub fn jump(&mut self, p: P2) { self.pos = p; self.last = Some(p); self.trail = None; }
}
