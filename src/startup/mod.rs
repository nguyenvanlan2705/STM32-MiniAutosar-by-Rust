//! Cortex-M4 startup and MCU-specific interrupt vector tables.

#![allow(non_snake_case)]

mod exceptions;
mod handlers;
mod reset;
mod vector;

#[cfg(feature = "stm32f407")]
mod vector_stm32f407;

#[cfg(feature = "stm32f411")]
mod vector_stm32f411;
