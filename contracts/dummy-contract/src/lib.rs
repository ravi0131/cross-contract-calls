#![cfg_attr(not(feature = "library"), no_std)]
#![allow(special_module_name)]
#![allow(unused_attributes)]
#[cfg(feature = "library")]
mod main;
use ckb_std::debug;
use ckb_std::error::SysError;
#[cfg(feature = "library")]
pub use main::program_entry;

extern crate alloc;
