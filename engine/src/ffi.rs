//! The module's exports. The page makes one game and passes its pointer back.

use crate::view::{color, EVENT_LEN, STATUS_LEN};
use crate::*;
use std::mem::offset_of;

/// Sizes and places the page needs to build its meshes, so they are written
/// down once. The page's `readView` names them in this order.
#[no_mangle]
pub static CONFIG: [f64; 34] = [
    COLS as f64, ROWS as f64, BRICK_W, BRICK_H, PITCH_X, PITCH_Y, TOP_Y,
    LEFT, RIGHT, TOP, BOTTOM,
    PADDLE_Y, PADDLE_H, PADDLE_BASE_W, BALL_R, BALL_Z,
    MAX_BALLS as f64, MAX_ITEMS as f64, MAX_SPARKS as f64, TRAIL as f64,
    STATUS_LEN as f64, EVENT_LEN as f64, color::COUNT as f64,
    offset_of!(View, status) as f64,
    offset_of!(View, balls) as f64,
    offset_of!(View, items) as f64,
    offset_of!(View, events) as f64,
    offset_of!(View, event_count) as f64,
    offset_of!(View, colors) as f64,
    offset_of!(View, trails) as f64,
    offset_of!(View, spark_pos) as f64,
    offset_of!(View, spark_color) as f64,
    offset_of!(View, bricks) as f64,
    std::mem::size_of::<View>() as f64,
];

#[no_mangle]
pub extern "C" fn game_new(seed: u32, dark: u32) -> *mut Game {
    Box::into_raw(Box::new(Game::new(seed, dark != 0)))
}

// SAFETY, for every function below: `game` came from `game_new`, is never
// freed, and the page is single-threaded, so the reference is unique.

#[no_mangle]
pub unsafe extern "C" fn game_view(game: *mut Game) -> *mut View {
    &mut (*game).view
}

#[no_mangle]
pub unsafe extern "C" fn game_random(game: *mut Game) -> f64 {
    (*game).random()
}

/// How rounds start from the next reset on. Out-of-range values are clamped.
#[no_mangle]
pub unsafe extern "C" fn game_configure(game: *mut Game, level: u32, lives: i32, speed: f64, lock_time: f64) {
    (*game).configure(Setup { level, lives, speed, lock_time })
}

#[no_mangle]
pub unsafe extern "C" fn game_reset(game: *mut Game) {
    (*game).reset()
}

/// One fixed step. `target` is where the mouse wants the paddle, or NaN.
#[no_mangle]
pub unsafe extern "C" fn game_update(game: *mut Game, dt: f64, steer: f64, target: f64, launch: u32) {
    let target = if target.is_nan() { None } else { Some(target) };
    (*game).update(dt, Input { steer, target, launch: launch != 0 })
}

/// One drawn frame. `scene`: 0 title, 1 playing, 2 paused, 3 any other screen.
#[no_mangle]
pub unsafe extern "C" fn game_animate(game: *mut Game, dt: f64, scene: u32) {
    let scene = match scene {
        0 => Scene::Title,
        1 => Scene::Playing,
        2 => Scene::Paused,
        _ => Scene::Other,
    };
    (*game).animate(dt, scene)
}

/// The shutters of this board: how many, and where each one is.
#[no_mangle]
pub unsafe extern "C" fn game_door_count(game: *mut Game) -> usize {
    (*game).layout().doors.len()
}

#[no_mangle]
pub unsafe extern "C" fn game_doors(game: *mut Game) -> *const layout::Door {
    (*game).layout().doors.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn game_max_doors(game: *mut Game) -> usize {
    (*game).max_doors()
}

/// This board's name, UTF-8.
#[no_mangle]
pub unsafe extern "C" fn game_name(game: *mut Game) -> *const u8 {
    (*game).layout().name.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn game_name_len(game: *mut Game) -> usize {
    (*game).layout().name.len()
}
