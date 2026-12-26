//! What the page sees. Everything here is `#[repr(C)]` and read straight out of
//! the module's memory, so a change must be matched in the page's `readView`.

use crate::{MAX_BALLS, MAX_BRICKS, MAX_ITEMS, MAX_SPARKS, TRAIL};

/// Hidden parts of a Points cloud are parked down here, out of sight.
pub const AWAY: f32 = -999.0;

/// Colours by number: the page fills `View::colors` in this order, then one per row.
pub mod color {
    pub const ACCENT: usize = 0;
    pub const RED: usize = 1;
    pub const CYAN: usize = 2;
    pub const YELLOW: usize = 3;
    pub const MAGENTA: usize = 4;
    pub const GREEN: usize = 5;
    pub const BACKGROUND: usize = 6;
    pub const ROW: usize = 7;
    pub const COUNT: usize = ROW + crate::ROWS;
}

/// How a brick looks.
pub mod look {
    pub const GONE: u8 = 0;
    pub const NORMAL: u8 = 1;
    pub const ARMOR: u8 = 2;
    pub const CRACKED: u8 = 3;
    pub const STEEL: u8 = 4;
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BallView {
    pub active: f64,
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ItemView {
    pub active: f64,
    pub kind: f64,
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub turn_y: f64,
    pub turn_z: f64,
}

#[repr(C)]
pub struct Status {
    pub score: f64,
    pub level: f64,
    pub lives: f64,
    pub combo: f64,
    pub power: f64,
    pub power_pulse: f64,
    pub can_launch: f64,
    pub paddle_x: f64,
    pub paddle_width: f64,
    pub locked: f64,
    pub steel_pulse: f64,
    pub elapsed: f64,
    pub shake: f64,
    pub in_cage: f64,
    /// The first ball in play, or -1.
    pub lead: f64,
}
pub const STATUS_LEN: usize = std::mem::size_of::<Status>() / 8;

pub const EVENT_LEN: usize = 6;
pub const MAX_EVENTS: usize = 256;

#[repr(C)]
pub struct View {
    pub status: Status,
    pub balls: [BallView; MAX_BALLS],
    pub items: [ItemView; MAX_ITEMS],
    pub events: [[f64; EVENT_LEN]; MAX_EVENTS],
    pub event_count: f64,
    pub colors: [[f32; 3]; color::COUNT],
    pub trails: [[[f32; 3]; TRAIL]; MAX_BALLS],
    pub spark_pos: [[f32; 3]; MAX_SPARKS],
    pub spark_color: [[f32; 3]; MAX_SPARKS],
    pub bricks: [u8; MAX_BRICKS],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    Square = 0,
    Triangle = 1,
    Sawtooth = 2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Banner {
    CageLock,
    CageOpen,
    /// An item was caught: its kind, the balls before and after, the power.
    Caught { kind: usize, before: usize, after: usize, power: f64 },
    BallLost,
    Level,
    Clear { bonus: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Sound { freq: f64, seconds: f64, wave: Wave, slide_to: f64, volume: f64 },
    Noise { seconds: f64, volume: f64, tone: f64 },
    Banner(Banner),
    /// Flash the screen in an item kind's colour.
    Flash { kind: usize },
    GameOver,
}

impl Event {
    pub fn encode(self) -> [f64; EVENT_LEN] {
        match self {
            Event::Sound { freq, seconds, wave, slide_to, volume } => {
                [0.0, freq, seconds, wave as u8 as f64, slide_to, volume]
            }
            Event::Noise { seconds, volume, tone } => [1.0, seconds, volume, tone, 0.0, 0.0],
            Event::Banner(banner) => match banner {
                Banner::CageLock => [2.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                Banner::CageOpen => [2.0, 1.0, 0.0, 0.0, 0.0, 0.0],
                Banner::Caught { kind, before, after, power } => {
                    [2.0, 2.0, kind as f64, before as f64, after as f64, power]
                }
                Banner::BallLost => [2.0, 3.0, 0.0, 0.0, 0.0, 0.0],
                Banner::Level => [2.0, 4.0, 0.0, 0.0, 0.0, 0.0],
                Banner::Clear { bonus } => [2.0, 5.0, bonus, 0.0, 0.0, 0.0],
            },
            Event::Flash { kind } => [3.0, kind as f64, 0.0, 0.0, 0.0, 0.0],
            Event::GameOver => [4.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        }
    }
}
