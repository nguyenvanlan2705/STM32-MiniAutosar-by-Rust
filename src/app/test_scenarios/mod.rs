#![allow(dead_code)]

pub mod common;
pub mod spi_async_eb;
pub mod spi_cancel;
pub mod spi_interruptible_preempt;
pub mod spi_priority_queue;
pub mod adc_sw_polling_convert;
pub mod adc_sw_polling_stop;
#[cfg(feature = "stm32f407")]
pub mod can_internal_loopback;

pub enum TestScenario {
    SpiAsyncEb,
    SpiCancel,
    SpiInterruptiblePreempt,
    SpiPriorityQueue,
    AdcSwPollingConvert,
    AdcSwPollingStop,
    #[cfg(feature = "stm32f407")]
    CanInternalLoopback,
}

#[cfg(feature = "stm32f407")]
pub const ACTIVE_TEST: TestScenario = TestScenario::CanInternalLoopback;
#[cfg(feature = "stm32f411")]
pub const ACTIVE_TEST: TestScenario = TestScenario::AdcSwPollingStop;

pub fn run_active_test() -> ! {
    match ACTIVE_TEST {
        TestScenario::SpiAsyncEb => spi_async_eb::run(),
        TestScenario::SpiCancel => spi_cancel::run(),
        TestScenario::SpiInterruptiblePreempt => spi_interruptible_preempt::run(),
        TestScenario::SpiPriorityQueue => spi_priority_queue::run(),
        TestScenario::AdcSwPollingConvert => adc_sw_polling_convert::run(),
        TestScenario::AdcSwPollingStop => adc_sw_polling_stop::run(),
        #[cfg(feature = "stm32f407")]
        TestScenario::CanInternalLoopback => can_internal_loopback::run(),
    }
}
