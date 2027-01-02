//! The rules of BREAKOUT: board, paddle, balls, cages, items, score and the
//! motion of every spark. It draws nothing and plays nothing. The page calls
//! `game_update` once per fixed step and `game_animate` once per frame, then
//! reads the `View` to place its meshes and the event list for sounds, banners
//! and flashes.
//!
//! The board is a vertical wall facing the camera: the balls and the paddle fly
//! on a plane just in front of the bricks, and every rule is plain arithmetic in
//! x and y. The field is narrow on purpose: thirteen bricks across, so the steel
//! cage fills the middle of it and most shots end up somewhere near a door.

mod ffi;
mod game;
pub mod layout;
mod math;
mod view;

pub use game::{Game, Input, Scene, Setup};
pub use view::{Banner, Event, View};

pub const COLS: usize = 13;
pub const ROWS: usize = 12;
pub const MAX_BRICKS: usize = COLS * ROWS;
pub const BRICK_W: f64 = 1.2;
pub const BRICK_H: f64 = 0.46;
pub const PITCH_X: f64 = 1.34;
pub const PITCH_Y: f64 = 0.6;

pub const LEFT: f64 = -8.85;
pub const RIGHT: f64 = 8.85;
pub const TOP: f64 = 7.9;
pub const BOTTOM: f64 = -8.4;
/// Row 0 sits against the ceiling: no way behind it.
const TOP_Y: f64 = TOP - 0.07 - BRICK_H / 2.0;

pub const PADDLE_Y: f64 = -6.85;
pub const PADDLE_H: f64 = 0.54;
pub const PADDLE_BASE_W: f64 = 3.8;
pub const PADDLE_MIN_W: f64 = 2.8;
pub const BALL_R: f64 = 0.22;
pub const BALL_Z: f64 = 0.6;

pub const MAX_BALLS: usize = 64;
pub const MAX_ITEMS: usize = 10;
pub const MAX_SPARKS: usize = 150;
pub const TRAIL: usize = 8;

pub fn cell_x(col: usize) -> f64 {
    (col as f64 - (COLS as f64 - 1.0) / 2.0) * PITCH_X
}

pub fn cell_y(row: usize) -> f64 {
    TOP_Y - row as f64 * PITCH_Y
}
