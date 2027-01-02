use crate::layout::{self, Cage, Door, Layout};
use crate::math::{atan2, cos, damp, hypot, side, sin};
use crate::view::{color, look, Banner, BallView, Event, ItemView, Status, View, Wave, AWAY};
use crate::view::{EVENT_LEN, MAX_EVENTS};
use crate::*;
use std::f64::consts::PI;

/// Far enough into a cage that a shutter can drop behind the ball.
const DEEP: f64 = 0.16;
const MAX_POWER: f64 = 64.0;

/// How a round starts. The page fills this from its launch options.
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub level: u32,
    pub lives: i32,
    /// Multiplies every ball speed.
    pub speed: f64,
    /// Seconds the cages stay locked.
    pub lock_time: f64,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup { level: 1, lives: 3, speed: 1.0, lock_time: 6.0 }
    }
}

pub struct Input {
    /// -1 left, 1 right, 0 neither.
    pub steer: f64,
    /// Where the mouse wants the paddle, if it is the mouse that steers.
    pub target: Option<f64>,
    pub launch: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Scene {
    Title,
    Playing,
    Paused,
    Other,
}

/// Item kinds, numbered as the page numbers their labels.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    X2 = 0,
    X8 = 1,
    Plus3 = 2,
    Plus8 = 3,
}

enum Effect {
    Multiply(usize),
    Add(usize),
}

impl Kind {
    fn effect(self) -> Effect {
        match self {
            Kind::X2 => Effect::Multiply(2),
            Kind::X8 => Effect::Multiply(8),
            Kind::Plus3 => Effect::Add(3),
            Kind::Plus8 => Effect::Add(8),
        }
    }

    fn fall(self) -> f64 {
        match self {
            Kind::X2 => 3.4,
            Kind::X8 => 3.0,
            Kind::Plus3 => 3.6,
            Kind::Plus8 => 3.2,
        }
    }

    fn color(self) -> usize {
        match self {
            Kind::X2 => color::YELLOW,
            Kind::X8 => color::MAGENTA,
            Kind::Plus3 => color::GREEN,
            Kind::Plus8 => color::CYAN,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Ball {
    active: bool,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    scale: f64,
}

impl Ball {
    fn aim(&mut self, angle: f64, speed: f64) {
        self.vx = sin(angle) * speed;
        self.vy = cos(angle) * speed;
    }

    fn set_speed(&mut self, speed: f64) {
        let mag = hypot(self.vx, self.vy);
        if mag != 0.0 {
            self.vx = (self.vx / mag) * speed;
            self.vy = (self.vy / mag) * speed;
        }
    }

    /// Push the ball out of a brick-sized box and bounce it. False if they do not touch.
    fn bounce_off(&mut self, x: f64, y: f64) -> bool {
        let (dx, dy) = (self.x - x, self.y - y);
        let ox = BRICK_W / 2.0 + BALL_R - dx.abs();
        let oy = BRICK_H / 2.0 + BALL_R - dy.abs();
        if ox <= 0.0 || oy <= 0.0 {
            return false;
        }
        if ox < oy {
            self.x += side(dx) * ox;
            self.vx = side(dx) * self.vx.abs();
        } else {
            self.y += side(dy) * oy;
            self.vy = side(dy) * self.vy.abs();
        }
        true
    }
}

#[derive(Clone, Copy)]
struct Item {
    active: bool,
    kind: Kind,
    x: f64,
    y: f64,
    vy: f64,
    phase: f64,
    scale: f64,
    turn_y: f64,
    turn_z: f64,
}

#[derive(Clone, Copy)]
struct Brick {
    index: usize,
    row: usize,
    x: f64,
    y: f64,
    alive: bool,
    steel: bool,
    hits: u32,
    points: f64,
    /// Steel drops nothing more before this time.
    drop_at: f64,
}

#[derive(Clone, Copy, Default)]
struct Spark {
    life: f64,
    max: f64,
    vel: [f64; 3],
    color: usize,
}

pub struct Game {
    pub view: View,
    seed: u32,
    dark: bool,
    setup: Setup,
    layouts: Vec<Layout>,

    bricks: Vec<Brick>,
    balls: [Ball; MAX_BALLS],
    items: [Item; MAX_ITEMS],
    sparks: [Spark; MAX_SPARKS],

    paddle_x: f64,
    paddle_width: f64,
    ball_stuck: bool,
    speed: f64,
    lives: i32,
    level: u32,
    score: f64,
    combo: f64,
    broken: u32,
    power: f64,
    power_pulse: f64,
    /// Hit-stop left, so a pickup lands like a punch.
    slow: f64,
    /// Time left before the next level, once a board is cleared.
    clearing: f64,
    elapsed: f64,
    shake: f64,

    steel_pulse: f64,
    steel_taught: bool,
    // When a ball slips through a door the shutters drop, the cages lock for a few
    // seconds and turn into an item shower. The doors reopen by themselves.
    locked: bool,
    lock_left: f64,
    next_drop: f64,
    cooldown: f64,
}

impl Game {
    pub fn new(seed: u32, dark: bool) -> Game {
        let item = Item {
            active: false, kind: Kind::X2, x: 0.0, y: 0.0, vy: 3.2, phase: 0.0,
            scale: 1.0, turn_y: 0.0, turn_z: 0.0,
        };
        let mut game = Game {
            view: View {
                status: Status {
                    score: 0.0, level: 1.0, lives: 3.0, combo: 1.0, power: 1.0, power_pulse: 0.0,
                    can_launch: 0.0, paddle_x: 0.0, paddle_width: PADDLE_BASE_W, locked: 0.0,
                    steel_pulse: 0.0, elapsed: 0.0, shake: 0.0, in_cage: 0.0, lead: -1.0,
                },
                balls: [BallView::default(); MAX_BALLS],
                items: [ItemView::default(); MAX_ITEMS],
                events: [[0.0; EVENT_LEN]; MAX_EVENTS],
                event_count: 0.0,
                colors: [[0.0; 3]; color::COUNT],
                trails: [[[0.0, AWAY, 0.0]; TRAIL]; MAX_BALLS],
                spark_pos: [[0.0, AWAY, 0.0]; MAX_SPARKS],
                spark_color: [[0.0; 3]; MAX_SPARKS],
                bricks: [look::GONE; MAX_BRICKS],
            },
            seed,
            dark,
            setup: Setup::default(),
            layouts: layout::all(),
            bricks: Vec::with_capacity(MAX_BRICKS),
            balls: [Ball { scale: 1.0, ..Ball::default() }; MAX_BALLS],
            items: [item; MAX_ITEMS],
            sparks: [Spark::default(); MAX_SPARKS],
            paddle_x: 0.0,
            paddle_width: PADDLE_BASE_W,
            ball_stuck: true,
            speed: 0.0,
            lives: 3,
            level: 1,
            score: 0.0,
            combo: 1.0,
            broken: 0,
            power: 1.0,
            power_pulse: 0.0,
            slow: 0.0,
            clearing: 0.0,
            elapsed: 0.0,
            shake: 0.0,
            steel_pulse: 0.0,
            steel_taught: false,
            locked: false,
            lock_left: 0.0,
            next_drop: 0.0,
            cooldown: 0.0,
        };
        for i in 0..MAX_ITEMS {
            game.items[i].phase = game.random() * PI * 2.0;
        }
        game
    }

    /// Seeded randomness (mulberry32), so one seed plays the same round every time.
    pub fn random(&mut self) -> f64 {
        self.seed = self.seed.wrapping_add(0x6d2b79f5);
        let s = self.seed;
        let mut t = (s ^ (s >> 15)).wrapping_mul(s | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }

    pub fn layout(&self) -> &Layout {
        &self.layouts[(self.level as usize - 1) % self.layouts.len()]
    }

    pub fn max_doors(&self) -> usize {
        self.layouts.iter().map(|layout| layout.doors.len()).max().unwrap_or(0)
    }

    /// Change how rounds start, from the next `reset` on.
    pub fn configure(&mut self, setup: Setup) {
        self.setup = Setup {
            level: setup.level.clamp(1, 27),
            lives: setup.lives.clamp(1, 9),
            speed: setup.speed.clamp(0.5, 2.0),
            lock_time: setup.lock_time.clamp(1.0, 30.0),
        };
    }

    pub fn reset(&mut self) {
        self.level = self.setup.level;
        self.lives = self.setup.lives;
        self.score = 0.0;
        self.combo = 1.0;
        self.broken = 0;
        self.power = 1.0;
        self.power_pulse = 0.0;
        self.slow = 0.0;
        self.clearing = 0.0;
        self.speed = self.base_speed();
        self.paddle_width = self.level_paddle();
        self.paddle_x = 0.0;
        self.build_board();
        self.serve();
        self.publish();
    }

    /// One fixed step of play.
    pub fn update(&mut self, dt: f64, input: Input) {
        self.step(dt, &input);
        self.publish();
    }

    fn step(&mut self, mut dt: f64, input: &Input) {
        if self.slow > 0.0 {
            self.slow -= dt;
            dt *= 0.35;
        }

        if self.clearing > 0.0 {
            self.clearing -= dt;
            self.move_paddle(dt, input);
            if self.ball_stuck {
                self.stick_ball();
            }
            if self.clearing <= 0.0 {
                self.next_level();
            }
            return;
        }

        // Checked here rather than after a hit, so the last brick still clears the
        // board even if the last ball is lost on the very same step.
        if !self.bricks.iter().any(|brick| brick.alive && !brick.steel) {
            self.clear_level();
            return;
        }

        self.move_paddle(dt, input);

        if self.ball_stuck {
            self.stick_ball();
            if input.launch {
                self.launch();
            }
            return;
        }

        self.update_items(dt);
        if !self.fly(dt) {
            self.lose_life();
            return;
        }
        self.update_cages(dt);
    }

    // --- balls ---------------------------------------------------------------

    fn base_speed(&self) -> f64 {
        (8.8 + (self.level as f64 - 1.0) * 0.9) * self.setup.speed
    }

    fn level_paddle(&self) -> f64 {
        (PADDLE_BASE_W - (self.level as f64 - 1.0) * 0.14).max(PADDLE_MIN_W)
    }

    fn rally_speed(&self) -> f64 {
        self.base_speed() + (self.broken as f64 * 0.045).min(2.4) * self.setup.speed
    }

    /// Move every ball, in steps short enough that none can skip through a
    /// brick. False once the last one is lost.
    fn fly(&mut self, dt: f64) -> bool {
        let substeps = ((self.speed * dt) / (BALL_R * 0.7)).ceil().max(1.0);
        let dt = dt / substeps;
        for _ in 0..substeps as u32 {
            for i in 0..MAX_BALLS {
                if !self.balls[i].active {
                    continue;
                }
                let b = &mut self.balls[i];
                b.x += b.vx * dt;
                b.y += b.vy * dt;
                self.collide_walls(i);
                self.collide_bricks(i);
                self.collide_paddle(i);
                if self.balls[i].y < BOTTOM - BALL_R * 1.5 {
                    self.lose_ball(i);
                }
            }
            if !self.balls.iter().any(|b| b.active) {
                return false;
            }
        }
        true
    }

    fn collide_walls(&mut self, i: usize) {
        let b = &mut self.balls[i];
        let (mut sides, mut ceiling) = (0, false);
        if b.x - BALL_R < LEFT {
            b.x = LEFT + BALL_R;
            b.vx = b.vx.abs();
            sides += 1;
        }
        if b.x + BALL_R > RIGHT {
            b.x = RIGHT - BALL_R;
            b.vx = -b.vx.abs();
            sides += 1;
        }
        if b.y + BALL_R > TOP {
            b.y = TOP - BALL_R;
            b.vy = -b.vy.abs();
            ceiling = true;
        }
        for _ in 0..sides {
            self.sound(300.0, 0.03, Wave::Square, 250.0, 0.02);
        }
        if ceiling {
            self.sound(360.0, 0.03, Wave::Square, 300.0, 0.02);
        }
    }

    fn collide_bricks(&mut self, i: usize) {
        if self.locked {
            // The closed shutters are solid for the moment.
            for d in 0..self.layout().doors.len() {
                let Door { x, y } = self.layout().doors[d];
                if self.balls[i].bounce_off(x, y) {
                    self.steel_pulse = self.steel_pulse.max(0.6);
                    self.sound(220.0, 0.04, Wave::Square, 180.0, 0.03);
                    return;
                }
            }
        }
        for k in 0..self.bricks.len() {
            let Brick { alive, x, y, .. } = self.bricks[k];
            if alive && self.balls[i].bounce_off(x, y) {
                self.hit_brick(k, i);
                return;
            }
        }
    }

    fn collide_paddle(&mut self, i: usize) {
        let Ball { x, y, vy, .. } = self.balls[i];
        let half = self.paddle_width / 2.0;
        let rest = PADDLE_Y + PADDLE_H / 2.0 + BALL_R;
        if vy >= 0.0 || (x - self.paddle_x).abs() > half + BALL_R || y > rest || y < PADDLE_Y - 0.3 {
            return;
        }
        let offset = ((x - self.paddle_x) / (half + 0.1)).clamp(-1.0, 1.0);
        self.speed = self.speed.max(self.base_speed());
        self.balls[i].y = rest + 0.02;
        self.balls[i].aim(offset * 1.05, self.speed);
        self.combo = 1.0;
        self.jolt(0.2);
        self.sound(180.0 + offset.abs() * 70.0, 0.07, Wave::Triangle, 360.0 + offset.abs() * 90.0, 0.1);
        self.noise(0.035, 0.05, 3800.0);
        self.burst(x, PADDLE_Y + 0.4, BALL_Z, color::ACCENT, 5, 3.0);
    }

    fn hit_brick(&mut self, k: usize, i: usize) {
        let brick = self.bricks[k];
        let (px, py) = (self.balls[i].x, self.balls[i].y);
        if brick.steel {
            self.hit_steel(k, px, py);
            return;
        }
        let tint = color::ROW + brick.row;
        self.bricks[k].hits -= 1;
        if self.bricks[k].hits > 0 {
            self.view.bricks[brick.index] = look::CRACKED;
            self.burst(px, py, 0.1, tint, 7, 4.5);
            self.sound(170.0, 0.07, Wave::Square, 120.0, 0.07);
            self.noise(0.06, 0.1, 2800.0);
            self.score += 5.0 * self.power;
            self.jolt(0.1);
            return;
        }
        self.bricks[k].alive = false;
        self.view.bricks[brick.index] = look::GONE;
        self.broken += 1;
        self.score += brick.points * self.combo * self.power;
        self.combo = (self.combo + 1.0).min(9.0);
        self.speed = self.rally_speed();
        for b in self.balls.iter_mut().filter(|b| b.active) {
            b.set_speed(self.speed);
        }
        self.burst(px, py, 0.1, tint, 14, 7.0);
        self.sound(520.0 + self.combo * 55.0, 0.08, Wave::Triangle, 900.0 + self.combo * 50.0, 0.07);
        self.noise(0.05, 0.07, 3200.0);
        self.jolt(0.14);
        // The first brick always teaches the mechanic.
        let kind = if self.broken == 1 { Some(Kind::X2) } else { self.brick_kind() };
        if let Some(kind) = kind {
            self.drop_item(brick.x, brick.y, kind);
        }
    }

    /// Steel never breaks, but it rings, and now and then an item falls out.
    fn hit_steel(&mut self, k: usize, px: f64, py: f64) {
        let brick = self.bricks[k];
        self.steel_pulse = 1.0;
        self.burst(px, py, 0.12, color::CYAN, 7, 4.8);
        let freq = 880.0 + self.random() * 320.0;
        let slide = 620.0 + self.random() * 160.0;
        self.sound(freq, 0.04, Wave::Triangle, slide, 0.045);
        self.noise(0.03, 0.05, 7200.0);
        self.jolt(0.07);
        let inside = self.cage_at(px, py, 0.0).is_some();
        let teach = !self.steel_taught;
        self.steel_taught = true;
        if teach || (self.elapsed >= brick.drop_at && (inside || self.random() < 0.25)) {
            self.bricks[k].drop_at = self.elapsed + 1.0 + self.random() * 0.8;
            let kind = if teach {
                Kind::X2
            } else if inside {
                self.cage_kind()
            } else if self.random() < 0.7 {
                Kind::X2
            } else {
                Kind::Plus3
            };
            self.drop_item(brick.x, brick.y, kind);
        }
    }

    fn lose_ball(&mut self, i: usize) {
        self.balls[i].active = false;
        self.burst(self.balls[i].x, BOTTOM + 0.7, BALL_Z, color::RED, 9, 5.5);
        self.jolt(0.16);
        self.sound(260.0, 0.09, Wave::Square, 140.0, 0.05);
    }

    fn stick_ball(&mut self) {
        let b = &mut self.balls[0];
        b.active = true;
        b.x = self.paddle_x;
        b.y = PADDLE_Y + PADDLE_H / 2.0 + BALL_R + 0.03;
        b.vx = 0.0;
        b.vy = 0.0;
    }

    /// Take every ball off the board and put one on the paddle.
    fn serve(&mut self) {
        for b in &mut self.balls {
            b.active = false;
        }
        self.ball_stuck = true;
        self.stick_ball();
        self.snap_trail(0);
    }

    fn launch(&mut self) {
        self.ball_stuck = false;
        self.speed = self.rally_speed();
        let lean = 0.14 + self.random() * 0.72;
        let angle = if self.random() < 0.5 { -lean } else { lean };
        self.balls[0].aim(angle, self.speed);
        self.snap_trail(0);
        self.sound(520.0, 0.1, Wave::Triangle, 880.0, 0.1);
        self.burst(self.balls[0].x, self.balls[0].y, BALL_Z, color::ACCENT, 6, 3.0);
    }

    fn snap_trail(&mut self, i: usize) {
        let Ball { x, y, .. } = self.balls[i];
        self.view.trails[i] = [[x as f32, y as f32, BALL_Z as f32]; TRAIL];
    }

    // --- paddle --------------------------------------------------------------

    fn move_paddle(&mut self, dt: f64, input: &Input) {
        if input.steer != 0.0 {
            self.paddle_x += input.steer * 38.0 * dt;
        } else if let Some(target) = input.target {
            self.paddle_x = damp(self.paddle_x, target, 20.0, dt);
        }
        let half = self.paddle_width / 2.0;
        self.paddle_x = self.paddle_x.clamp(LEFT + half + 0.25, RIGHT - half - 0.25);
    }

    // --- cages ---------------------------------------------------------------

    /// The cage a point is in. `margin` shrinks each cage: 0 is anywhere
    /// between its walls, DEEP is clear of the doors.
    fn cage_at(&self, x: f64, y: f64, margin: f64) -> Option<&Cage> {
        self.layout().cages.iter().find(|cage| {
            x > cage.left + margin && x < cage.right - margin
                && y > cage.bottom + margin && y < cage.top - margin
        })
    }

    fn any_ball_in_cage(&self, margin: f64) -> bool {
        self.balls.iter().any(|b| b.active && self.cage_at(b.x, b.y, margin).is_some())
    }

    fn update_cages(&mut self, dt: f64) {
        self.cooldown = (self.cooldown - dt).max(0.0);
        if !self.locked && self.cooldown <= 0.0 && self.any_ball_in_cage(DEEP) {
            self.lock_cages();
        }
        if !self.locked {
            return;
        }
        self.lock_left -= dt;
        self.next_drop -= dt;
        if self.next_drop <= 0.0 {
            self.next_drop = 0.42 + self.random() * 0.22;
            let pick = self.random();
            let cages = &self.layout().cages;
            let Cage { left, right, top, .. } = cages[(pick * cages.len() as f64) as usize];
            let x = left + 0.5 + self.random() * (right - left - 1.0);
            let kind = self.cage_kind();
            self.drop_item(x, top - 0.5, kind);
        }
        if self.lock_left <= 0.0 {
            self.unlock_cages();
        }
    }

    fn lock_cages(&mut self) {
        self.locked = true;
        self.lock_left = self.setup.lock_time;
        self.next_drop = 0.12;
        self.steel_pulse = 1.0;
        for i in 0..MAX_BALLS {
            let Ball { active, x, y, .. } = self.balls[i];
            if !active || self.cage_at(x, y, 0.0).is_none() {
                continue;
            }
            // Stir it, so it rattles every wall.
            self.balls[i].vx += (self.random() - 0.5) * 4.5;
            self.balls[i].vy += (self.random() - 0.5) * 4.5;
            self.balls[i].set_speed(self.speed);
        }
        self.jolt(0.35);
        self.emit(Event::Banner(Banner::CageLock));
        self.sound(130.81, 0.3, Wave::Sawtooth, 65.41, 0.12);
        self.sound(392.0, 0.28, Wave::Square, 783.99, 0.06);
        self.noise(0.18, 0.1, 2200.0);
    }

    fn unlock_cages(&mut self) {
        self.locked = false;
        self.lock_left = 0.0;
        self.cooldown = 1.2; // let the ball actually leave first
        self.steel_pulse = 1.0;
        // Aim every trapped ball straight at its nearest door, so the game always
        // gets back to the bricks instead of bouncing in there forever.
        for i in 0..MAX_BALLS {
            let Ball { active, x, y, .. } = self.balls[i];
            if !active {
                continue;
            }
            let Some(cage) = self.cage_at(x, y, 0.0) else { continue };
            let mut nearest = None;
            let mut nearest_d = f64::INFINITY;
            for door in &cage.doors {
                let d = hypot(door.x - x, door.y - y);
                if d < nearest_d {
                    (nearest, nearest_d) = (Some(*door), d);
                }
            }
            let Some(door) = nearest else { continue };
            let d = if nearest_d == 0.0 { 1.0 } else { nearest_d };
            self.balls[i].vx = ((door.x - x) / d) * self.speed;
            self.balls[i].vy = ((door.y - y) / d) * self.speed;
        }
        self.jolt(0.2);
        self.emit(Event::Banner(Banner::CageOpen));
        self.sound(523.25, 0.16, Wave::Triangle, 1046.5, 0.1);
        self.noise(0.12, 0.05, 6000.0);
    }

    // --- items ---------------------------------------------------------------

    fn cage_kind(&mut self) -> Kind {
        match self.random() {
            r if r < 0.26 => Kind::X8,
            r if r < 0.38 => Kind::Plus8,
            r if r < 0.66 => Kind::Plus3,
            _ => Kind::X2,
        }
    }

    fn brick_kind(&mut self) -> Option<Kind> {
        match self.random() {
            r if r < 0.02 => Some(Kind::X8),
            r if r < 0.03 => Some(Kind::Plus8),
            r if r < 0.062 => Some(Kind::Plus3),
            r if r < 0.122 => Some(Kind::X2),
            _ => None,
        }
    }

    fn drop_item(&mut self, x: f64, y: f64, kind: Kind) {
        let Some(slot) = self.items.iter().position(|item| !item.active) else { return };
        let phase = self.random() * PI * 2.0;
        self.items[slot] = Item {
            active: true, kind, x, y, vy: kind.fall(), phase, scale: 0.25, ..self.items[slot]
        };
    }

    fn clear_items(&mut self) {
        for item in &mut self.items {
            item.active = false;
        }
    }

    fn update_items(&mut self, dt: f64) {
        for i in 0..MAX_ITEMS {
            if !self.items[i].active {
                continue;
            }
            self.items[i].y -= self.items[i].vy * dt;
            let Item { x, y, .. } = self.items[i];
            if y < BOTTOM - 0.6 {
                self.items[i].active = false;
            } else if y < PADDLE_Y + 1.0 && y > PADDLE_Y - 0.8
                && (x - self.paddle_x).abs() < self.paddle_width / 2.0 + 0.5
            {
                self.collect_item(i);
            }
        }
    }

    fn collect_item(&mut self, i: usize) {
        self.items[i].active = false;
        let Item { kind, x, y, .. } = self.items[i];
        let big = matches!(kind, Kind::X8 | Kind::Plus8);

        self.power_pulse = 1.0;
        self.slow = match kind {
            Kind::X8 => 0.3,
            Kind::Plus8 => 0.22,
            Kind::X2 => 0.18,
            Kind::Plus3 => 0.12,
        };
        self.shake = 0.9;
        let before = self.balls.iter().filter(|b| b.active).count();
        let added = match kind.effect() {
            Effect::Multiply(n) => {
                self.score += 50.0 * n as f64;
                self.power = (self.power * n as f64).min(MAX_POWER);
                self.multiply_balls(n, kind.color())
            }
            Effect::Add(n) => {
                self.score += 50.0 * n as f64;
                self.add_balls(n, kind.color())
            }
        };
        let (count, force) = if big { (42, 11.0) } else { (24, 8.0) };
        self.burst(x, y, 0.7, kind.color(), count, force);
        self.emit(Event::Flash { kind: kind as usize });
        self.emit(Event::Banner(Banner::Caught {
            kind: kind as usize, before, after: before + added, power: self.power,
        }));
        match kind {
            Kind::X8 => {
                self.sound(196.0, 0.4, Wave::Sawtooth, 1568.0, 0.1);
                self.sound(523.25, 0.25, Wave::Triangle, 2093.0, 0.08);
                self.sound(1046.5, 0.18, Wave::Square, 1568.0, 0.05);
            }
            Kind::X2 => {
                self.sound(262.0, 0.4, Wave::Sawtooth, 1046.0, 0.1);
                self.sound(392.0, 0.25, Wave::Triangle, 1568.0, 0.08);
                self.sound(1046.5, 0.18, Wave::Square, 1568.0, 0.05);
            }
            Kind::Plus8 => {
                self.sound(293.66, 0.24, Wave::Triangle, 1174.66, 0.1);
                self.sound(440.0, 0.18, Wave::Triangle, 1760.0, 0.07);
            }
            Kind::Plus3 => {
                self.sound(349.23, 0.24, Wave::Triangle, 880.0, 0.1);
                self.sound(523.25, 0.18, Wave::Triangle, 1318.5, 0.07);
            }
        }
        self.noise(0.2, 0.12, 6000.0);
    }

    /// A new ball beside `src`, flying off at `spread` from its course. False if
    /// every ball is already in play.
    fn split_ball(&mut self, src: usize, spread: f64) -> bool {
        let Some(slot) = self.balls.iter().position(|b| !b.active) else { return false };
        let Ball { x, y, vx, vy, .. } = self.balls[src];
        let angle = atan2(vx, vy) + spread;
        let mag = hypot(vx, vy);
        let dst = &mut self.balls[slot];
        dst.active = true;
        dst.x = x + sin(angle) * 0.22;
        dst.y = y + cos(angle) * 0.22;
        dst.aim(angle, if mag == 0.0 { self.speed } else { mag });
        self.snap_trail(slot);
        true
    }

    fn balls_in_play(&self) -> ([usize; MAX_BALLS], usize) {
        let (mut list, mut count) = ([0; MAX_BALLS], 0);
        for (i, _) in self.balls.iter().enumerate().filter(|(_, b)| b.active) {
            list[count] = i;
            count += 1;
        }
        (list, count)
    }

    /// Every ball already in flight splits in place: x2 doubles the swarm, x8
    /// multiplies it eightfold. Nothing new is launched from the paddle.
    fn multiply_balls(&mut self, factor: usize, tint: usize) -> usize {
        let (sources, count) = self.balls_in_play();
        let step = if factor > 4 { 0.16 } else { 0.4 };
        let mut added = 0;
        for &src in &sources[..count] {
            let mut cloned = false;
            for i in 1..factor {
                if !self.split_ball(src, (i as f64 - (factor as f64 - 1.0) / 2.0) * step) {
                    break;
                }
                cloned = true;
                added += 1;
            }
            if !cloned {
                break;
            }
            self.burst(self.balls[src].x, self.balls[src].y, BALL_Z, tint, 4, 4.0);
        }
        added
    }

    /// Flat +N items: a few balls peel off the existing swarm, spread out, and
    /// the count goes up by exactly N (never a multiplier).
    fn add_balls(&mut self, n: usize, tint: usize) -> usize {
        let (sources, count) = self.balls_in_play();
        if count == 0 {
            return 0;
        }
        for i in 0..n {
            let src = sources[i % count];
            if !self.split_ball(src, ((i % 5) as f64 - 2.0) * 0.26) {
                return i;
            }
            self.burst(self.balls[src].x, self.balls[src].y, BALL_Z, tint, 3, 3.0);
        }
        n
    }

    // --- rounds --------------------------------------------------------------

    fn build_board(&mut self) {
        self.clear_items();
        self.steel_pulse = 0.0;
        self.steel_taught = false;
        self.locked = false;
        self.lock_left = 0.0;
        self.next_drop = 0.0;
        self.cooldown = 0.0;
        self.bricks.clear();
        let tough_rows = self.level.min(3) as usize;
        for index in 0..MAX_BRICKS {
            let (row, col) = (index / COLS, index % COLS);
            let kind = self.layout().at(row as isize, col as isize);
            let steel = kind == b'S';
            if !steel && kind != b'#' {
                self.view.bricks[index] = look::GONE;
                continue;
            }
            let tough = row < tough_rows && !steel;
            self.view.bricks[index] =
                if steel { look::STEEL } else if tough { look::ARMOR } else { look::NORMAL };
            let points = (10 + (ROWS - 1 - row) * 4 + if tough { 15 } else { 0 }) as f64;
            self.bricks.push(Brick {
                index, row, x: cell_x(col), y: cell_y(row), alive: true, steel,
                hits: if tough { 2 } else { 1 },
                points: if steel { 0.0 } else { points },
                drop_at: 0.0,
            });
        }
    }

    fn clear_level(&mut self) {
        let bonus = 100.0 * self.level as f64 * self.power;
        self.score += bonus;
        self.combo = 1.0;
        self.clearing = 1.9;
        self.clear_items();
        self.serve();
        self.jolt(0.25);
        self.emit(Event::Banner(Banner::Clear { bonus }));
        self.sound(523.25, 0.2, Wave::Triangle, 523.25, 0.1);
        self.sound(659.25, 0.32, Wave::Triangle, 659.25, 0.09);
        self.sound(783.99, 0.46, Wave::Triangle, 783.99, 0.08);
        self.noise(0.3, 0.06, 5500.0);
    }

    fn next_level(&mut self) {
        self.level += 1;
        self.build_board();
        self.speed = self.base_speed();
        self.paddle_width = self.level_paddle();
        self.serve();
        self.emit(Event::Banner(Banner::Level));
        self.sound(659.25, 0.14, Wave::Triangle, 659.25, 0.1);
        self.sound(987.77, 0.22, Wave::Triangle, 987.77, 0.08);
    }

    fn lose_life(&mut self) {
        self.lives -= 1;
        self.combo = 1.0;
        self.power = 1.0;
        self.slow = 0.0;
        self.clear_items();
        self.shake = 0.7;
        self.noise(0.55, 0.35, 500.0);
        self.sound(220.0, 0.4, Wave::Sawtooth, 55.0, 0.16);
        self.burst(self.paddle_x, BOTTOM + 0.6, BALL_Z, color::RED, 22, 8.0);
        if self.lives <= 0 {
            self.emit(Event::GameOver);
            return;
        }
        self.speed = self.base_speed();
        self.serve();
        self.emit(Event::Banner(Banner::BallLost));
        self.sound(440.0, 0.12, Wave::Triangle, 330.0, 0.08);
    }

    // --- effects -------------------------------------------------------------

    fn jolt(&mut self, amount: f64) {
        self.shake = self.shake.max(amount);
    }

    fn emit(&mut self, event: Event) {
        let count = self.view.event_count as usize;
        // The page empties the list after every step; only sounds can ever crowd it.
        if count < MAX_EVENTS {
            self.view.events[count] = event.encode();
            self.view.event_count += 1.0;
        } else if !matches!(event, Event::Sound { .. } | Event::Noise { .. }) {
            self.view.events[MAX_EVENTS - 1] = event.encode();
        }
    }

    fn sound(&mut self, freq: f64, seconds: f64, wave: Wave, slide_to: f64, volume: f64) {
        self.emit(Event::Sound { freq, seconds, wave, slide_to, volume });
    }

    fn noise(&mut self, seconds: f64, volume: f64, tone: f64) {
        self.emit(Event::Noise { seconds, volume, tone });
    }

    fn burst(&mut self, x: f64, y: f64, z: f64, tint: usize, count: usize, force: f64) {
        let mut spawned = 0;
        for i in 0..MAX_SPARKS {
            if spawned == count {
                break;
            }
            if self.sparks[i].life > 0.0 {
                continue;
            }
            let life = 0.4 + self.random() * 0.4;
            let vel = [
                (self.random() * 2.0 - 1.0) * force,
                (self.random() * 2.0 - 1.0) * force * 0.7 + force * 0.25,
                (self.random() * 2.0 - 1.0) * force * 0.4,
            ];
            self.sparks[i] = Spark { life, max: life, vel, color: tint };
            self.view.spark_pos[i] = [x as f32, y as f32, z as f32];
            self.view.spark_color[i] = self.view.colors[tint];
            spawned += 1;
        }
    }

    /// Everything that moves without touching the rules, once per drawn frame.
    pub fn animate(&mut self, dt: f64, scene: Scene) {
        self.elapsed += dt;
        if scene != Scene::Paused {
            if scene == Scene::Title {
                self.paddle_x = sin(self.elapsed * 0.75) * 4.6;
                self.stick_ball();
                self.balls[0].y += sin(self.elapsed * 2.2) * 0.1;
            }
            self.animate_balls();
            self.animate_items(dt);
            self.animate_sparks(dt);
            self.steel_pulse = (self.steel_pulse - dt * 2.2).max(0.0);
        }
        self.publish();
        // The page draws these as they were, and they fade for the next frame.
        self.shake = (self.shake - dt).max(0.0);
        self.power_pulse = (self.power_pulse - dt * 4.0).max(0.0);
    }

    /// Comet tails chase each ball, each point chasing the one before it.
    fn animate_balls(&mut self) {
        for (i, b) in self.balls.iter_mut().enumerate() {
            let trail = &mut self.view.trails[i];
            if !b.active || self.ball_stuck {
                for point in trail {
                    point[1] = AWAY;
                }
                continue;
            }
            let mut lead = [b.x, b.y, BALL_Z];
            for point in trail {
                for axis in 0..3 {
                    let at = point[axis] as f64;
                    point[axis] = (at + (lead[axis] - at) * 0.44) as f32;
                    lead[axis] = point[axis] as f64;
                }
            }
            b.scale = 1.0 + sin(self.elapsed * 7.0 + i as f64) * 0.035;
        }
    }

    fn animate_items(&mut self, dt: f64) {
        for item in self.items.iter_mut().filter(|item| item.active) {
            item.turn_z = sin(self.elapsed * 4.0 + item.phase) * 0.14;
            item.turn_y = sin(self.elapsed * 2.4 + item.phase) * 0.18;
            item.scale = damp(item.scale, 1.0, 12.0, dt);
        }
    }

    fn animate_sparks(&mut self, dt: f64) {
        let background = if self.dark { [0.0; 3] } else { self.view.colors[color::BACKGROUND] };
        for (i, spark) in self.sparks.iter_mut().enumerate() {
            if spark.life <= 0.0 {
                continue;
            }
            spark.life -= dt;
            let pos = &mut self.view.spark_pos[i];
            if spark.life <= 0.0 {
                pos[1] = AWAY;
                continue;
            }
            spark.vel[1] -= 16.0 * dt;
            let drag = (1.0 - 2.2 * dt).max(0.0);
            let fade = spark.life / spark.max;
            for axis in 0..3 {
                spark.vel[axis] *= drag;
                pos[axis] = (pos[axis] as f64 + spark.vel[axis] * dt) as f32;
                let (from, to) = (background[axis] as f64, self.view.colors[spark.color][axis] as f64);
                self.view.spark_color[i][axis] = (from + (to - from) * fade) as f32;
            }
        }
    }

    /// Copy what the page draws into the view.
    fn publish(&mut self) {
        let lead = self.balls.iter().position(|b| b.active);
        self.view.status = Status {
            score: self.score,
            level: self.level as f64,
            lives: self.lives.max(0) as f64,
            combo: self.combo,
            power: self.power,
            power_pulse: self.power_pulse,
            can_launch: (self.ball_stuck && self.clearing <= 0.0) as u8 as f64,
            paddle_x: self.paddle_x,
            paddle_width: self.paddle_width,
            locked: self.locked as u8 as f64,
            steel_pulse: self.steel_pulse,
            elapsed: self.elapsed,
            shake: self.shake,
            in_cage: self.any_ball_in_cage(0.0) as u8 as f64,
            lead: lead.map_or(-1.0, |i| i as f64),
        };
        for (view, b) in self.view.balls.iter_mut().zip(&self.balls) {
            *view = BallView { active: b.active as u8 as f64, x: b.x, y: b.y, scale: b.scale };
        }
        for (view, item) in self.view.items.iter_mut().zip(&self.items) {
            *view = ItemView {
                active: item.active as u8 as f64, kind: item.kind as u8 as f64, x: item.x, y: item.y,
                scale: item.scale, turn_y: item.turn_y, turn_z: item.turn_z,
            };
        }
    }
}
