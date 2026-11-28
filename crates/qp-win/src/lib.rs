//! Windows integration for QuickPeek. All `unsafe` code in the project lives in
//! this crate.
//!
//! The modules without `cfg(windows)` hold plain logic, so it can be tested on
//! any machine.

#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod controls;
pub mod focus_info;
pub mod options;
pub mod report;
pub mod startup;
pub mod views;

#[cfg(windows)]
pub mod explorer;
#[cfg(windows)]
pub mod focus;
#[cfg(windows)]
pub mod hook;
#[cfg(windows)]
pub mod shell;
#[cfg(windows)]
pub mod watch;
#[cfg(windows)]
pub mod window;
