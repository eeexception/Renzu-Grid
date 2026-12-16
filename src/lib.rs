//! Renzu Grid architecture proposal. This crate defines contracts only.
//!
//! Clients and adapters use [`api`]. Only the coordinator and its storage
//! adapters need [`storage`]. See `docs/architecture.md` for lifecycle rules.

#![doc = include_str!("../docs/architecture.md")]

pub mod api;
pub mod id;
pub mod media;
pub mod storage;
pub mod task;
pub mod workflow;
