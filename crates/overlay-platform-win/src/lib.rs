#[cfg(windows)]
mod app;
#[cfg(windows)]
mod d2d_renderer;
#[cfg(windows)]
mod obs_window;
#[cfg(windows)]
mod pointer_overlay;
#[cfg(windows)]
mod raw_input;
#[cfg(windows)]
mod zoom;

#[cfg(windows)]
pub use app::run_windows_overlay;
