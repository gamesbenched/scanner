//! Reads the hardware. Only Windows is supported. Other systems return sample data, so the
//! interface can be worked on there.

#[cfg(any(not(windows), test))]
pub mod sample;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
pub use sample::read;
#[cfg(windows)]
pub use windows::read;

pub const IS_SAMPLE: bool = cfg!(not(windows));
