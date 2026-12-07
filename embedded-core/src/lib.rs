#![cfg_attr(not(test), no_std)]
pub mod analogue;
pub mod cursor;
pub mod display;
pub mod display_driver;
pub mod frame;
pub mod input;
pub mod input_device;
pub mod output;
pub mod service;
pub mod shift_register;

#[cfg(test)]
mod mocks;
