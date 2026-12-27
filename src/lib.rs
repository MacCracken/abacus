//! Abacus — Desktop Calculator & Unit Converter
//!
//! GUI for the abaco math engine: expression evaluation, unit conversion, natural
//! language input and function plotting. The binary is a thin wrapper; this library
//! exists so that tests and benchmarks can drive the application without a window.

pub mod app;
pub mod calculator;
pub mod config;
pub mod converter;
pub mod engine;
pub mod error;
pub mod history;
pub mod nl;
pub mod plot;
pub mod storage;
pub mod theme;
pub mod units;
