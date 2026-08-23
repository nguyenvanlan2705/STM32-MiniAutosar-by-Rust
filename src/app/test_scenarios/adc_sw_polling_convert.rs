// Test name:
//     ADC software-triggered polling conversion
//
// Description:
//     Verifies the public ADC MCAL group flow without using the old internal
//     channel/register helpers. Adc_Init() is already called by
//     scheduler_oneshot_task() before this scenario starts.
//
// Input/setup:
//     Group: ADC_GROUP_0 (group ID 0)
//     Logical channel: channel ID 0
//     Hardware mapping: ADC1_IN8 on PB0
//     Access mode: single
//     Trigger source: software
//
// Hardware checkpoints:
//     PB0 -> GND:  last_raw_value should be close to 0.
//     PB0 -> 3.3V: last_raw_value should be close to 4095.
//
// Expected software behavior:
//     Adc_SetupResultBuffer() returns ADC_E_OK once.
//     Adc_StartGroupConversion() changes the group status to ADC_BUSY.
//     Adc_MainFunction_Handling() polls EOC without blocking.
//     On EOC, the result buffer is updated and status becomes ADC_COMPLETED.
//     completed_count increments for every successful conversion.
//     failed_count remains 0.

use crate::app::test_scenarios::common::delay;
use crate::mcal::adc::adc::{
    Adc_GetGroupStatus, Adc_MainFunction_Handling, Adc_ReadGroup, Adc_SetupResultBuffer, Adc_StartGroupConversion,
};
use crate::mcal::adc_type::{Adc_ReturnType, Adc_StatusType, Adc_ValueGroupType};

const ADC_TEST_GROUP: u8 = 0;
const ADC_12_BIT_MAX: u16 = 4095;

pub fn run() -> ! {
    let mut result_buffer: Adc_ValueGroupType = 0;
    let mut last_raw_value: u16 = 0;
    let mut completed_count: u32 = 0;
    let mut failed_count: u32 = 0;
    let mut conversion_started = false;

    let setup_return = Adc_SetupResultBuffer(ADC_TEST_GROUP, &mut result_buffer);
    if setup_return != Adc_ReturnType::ADC_E_OK {
        failed_count = failed_count.wrapping_add(1);
    }

    loop {
        if setup_return == Adc_ReturnType::ADC_E_OK && !conversion_started {
            let start_return = Adc_StartGroupConversion(ADC_TEST_GROUP);
            if start_return == Adc_ReturnType::ADC_E_OK {
                conversion_started = true;
            } else {
                failed_count = failed_count.wrapping_add(1);
                delay(100_000);
            }
        }

        Adc_MainFunction_Handling();

        match Adc_GetGroupStatus(ADC_TEST_GROUP) {
            Some(Adc_StatusType::ADC_BUSY) => {}
            Some(Adc_StatusType::ADC_COMPLETED) => {
                let rs = Adc_ReadGroup(ADC_TEST_GROUP, &mut last_raw_value);
                if last_raw_value <= ADC_12_BIT_MAX && rs == Adc_ReturnType::ADC_E_OK{
                    completed_count = completed_count.wrapping_add(1);
                } else {
                    failed_count = failed_count.wrapping_add(1);
                }
                conversion_started = false;
                delay(100_000);
            }
            Some(Adc_StatusType::ADC_IDLE) => {}
            Some(Adc_StatusType::ADC_STREAM_COMPLETED) | None => {
                failed_count = failed_count.wrapping_add(1);
                conversion_started = false;
                delay(100_000);
            }
        }

        // Keep these observables alive for a debugger/memory watch session.
        core::hint::black_box(last_raw_value);
        core::hint::black_box(completed_count);
        core::hint::black_box(failed_count);
    }
}
