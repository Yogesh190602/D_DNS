//! PeerHost — LAN website hosting with peer fallback.
//!
//! This crate is built as both a binary (`peerhost`) and a library so
//! integration tests in `tests/` can import the internals directly.

pub mod cli;
pub mod config;
pub mod db;
pub mod gui;
pub mod mdns;
pub mod server;
pub mod storage;
pub mod sync;
pub mod utils;
pub mod watcher;
