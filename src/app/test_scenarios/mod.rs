#![allow(dead_code)]

pub mod common;
pub mod spi_async_eb;
pub mod spi_cancel;
pub mod spi_interruptible_preempt;
pub mod spi_priority_queue;

pub enum TestScenario {
    SpiAsyncEb,
    SpiCancel,
    SpiInterruptiblePreempt,
    SpiPriorityQueue,
}

pub const ACTIVE_TEST: TestScenario = TestScenario::SpiInterruptiblePreempt;

pub fn run_active_test() -> ! {
    match ACTIVE_TEST {
        TestScenario::SpiAsyncEb => spi_async_eb::run(),
        TestScenario::SpiCancel => spi_cancel::run(),
        TestScenario::SpiInterruptiblePreempt => spi_interruptible_preempt::run(),
        TestScenario::SpiPriorityQueue => spi_priority_queue::run(),
    }
}
