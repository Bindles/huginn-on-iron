//! A throwaway probe for the three port specs in `docs/port-specs`.
//!
//! Every type, route, query, association, migration, controller action, job,
//! mailer, channel and storage call the specs rely on appears here in the
//! shape the specs use it. `cargo check` proves the Rust API; the tests in
//! `tests/probe.rs` cover the claims a compile cannot see (which HTTP method a
//! route registers, what `page()` offsets to, what `update_columns` takes).
//!
//! This crate is not an application. It writes no database in normal use and
//! is never deployed.

#![allow(dead_code)]

pub mod app;
pub mod controllers;
pub mod helpers_view;
pub mod models;
pub mod queries;
pub mod routes;
pub mod schema;
pub mod services;
pub mod session_surface;
