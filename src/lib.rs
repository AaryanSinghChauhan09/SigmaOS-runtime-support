#![forbid(unsafe_code)]
//! SigmaOS-runtime-support — shared primitives extracted from the
//! SigmaOS-system monolith: config, error, crypto entropy, klib shims,
//! service lifecycle, and orchestrator helpers.

pub mod config;
pub mod crypto;
pub mod error;
pub mod klib;
pub mod orchestrator;
pub mod service;
