//! Platform-independent logic for QuickPeek.
//!
//! Nothing here talks to Windows or Tauri, so every rule can be unit-tested on
//! any machine.

#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod classify;
pub mod keys;
pub mod range;
pub mod settings;
