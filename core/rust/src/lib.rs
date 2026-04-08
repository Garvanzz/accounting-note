//! accounting-core: Shared business logic for the personal accounting app.
//!
//! This crate provides platform-agnostic rules for:
//! - Ledger / transaction accounting
//! - Loan and installment management
//! - Budget tracking and over-limit detection
//! - SQLite local persistence
//! - Sync record management

pub mod domain;
pub mod ledger;
pub mod loan;
pub mod budget;
pub mod storage;
pub mod ffi;

pub use domain::*;
