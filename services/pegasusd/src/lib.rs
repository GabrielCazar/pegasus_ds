#![forbid(unsafe_code)]

//! Entry point shared by the Linux binary and the `CarlIO` integration build.

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub use linux::run;
