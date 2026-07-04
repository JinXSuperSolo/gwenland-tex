#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod addons;
pub mod error;
pub mod ir;
pub mod math;
pub mod parser;

pub use parser::parse;
