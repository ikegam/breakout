//! Floating-point functions. In the browser they are the page's own `Math`,
//! which keeps the module small; natively (for `cargo test`) they are std's.

#[cfg(target_arch = "wasm32")]
mod imp {
    #[link(wasm_import_module = "math")]
    extern "C" {
        #[link_name = "sin"]
        fn js_sin(x: f64) -> f64;
        #[link_name = "cos"]
        fn js_cos(x: f64) -> f64;
        #[link_name = "exp"]
        fn js_exp(x: f64) -> f64;
        #[link_name = "atan2"]
        fn js_atan2(y: f64, x: f64) -> f64;
        #[link_name = "hypot"]
        fn js_hypot(x: f64, y: f64) -> f64;
    }
    // SAFETY: pure functions of their arguments, supplied at instantiation.
    pub fn sin(x: f64) -> f64 { unsafe { js_sin(x) } }
    pub fn cos(x: f64) -> f64 { unsafe { js_cos(x) } }
    pub fn exp(x: f64) -> f64 { unsafe { js_exp(x) } }
    pub fn atan2(y: f64, x: f64) -> f64 { unsafe { js_atan2(y, x) } }
    pub fn hypot(x: f64, y: f64) -> f64 { unsafe { js_hypot(x, y) } }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    pub fn sin(x: f64) -> f64 { x.sin() }
    pub fn cos(x: f64) -> f64 { x.cos() }
    pub fn exp(x: f64) -> f64 { x.exp() }
    pub fn atan2(y: f64, x: f64) -> f64 { y.atan2(x) }
    pub fn hypot(x: f64, y: f64) -> f64 { x.hypot(y) }
}

pub use imp::*;

/// Frame-rate independent easing of `from` towards `to`.
pub fn damp(from: f64, to: f64, lambda: f64, dt: f64) -> f64 {
    let t = 1.0 - exp(-lambda * dt);
    (1.0 - t) * from + t * to
}

/// The sign of `x`, with zero counting as positive.
pub fn side(x: f64) -> f64 {
    if x < 0.0 { -1.0 } else { 1.0 }
}
