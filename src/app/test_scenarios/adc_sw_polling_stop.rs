// Test name:
//     ADC software polling stop and buffer negative cases
//
// Description:
//     Verifies Adc_StopGroupConversion() and the result-buffer API contract.
//     Adc_Init() is called by scheduler_oneshot_task() before this test starts.
//
// Test sequence:
//     1. SetupResultBuffer(null) must fail.
//     2. StartGroupConversion without a registered buffer must fail.
//     3. SetupResultBuffer(valid) must succeed.
//     4. StartGroupConversion must enter ADC_BUSY.
//     5. StopGroupConversion must return the group to ADC_IDLE.
//     6. MainFunction after Stop must not consume a stale EOC.
//     7. Start again without another SetupResultBuffer must succeed.
//     8. After completion, ReadGroup(null) must fail and preserve ADC_COMPLETED.
//     9. ReadGroup(valid) must succeed and return the group to ADC_IDLE.
//
// Expected debugger values after test_done becomes true:
//     passed_count = 12
//     failed_count = 0
//     group_status = Some(ADC_IDLE)
//     last_raw_value is in the 12-bit range 0..=4095

use crate::mcal::adc::adc::{
    Adc_GetGroupStatus, Adc_MainFunction_Handling, Adc_ReadGroup, Adc_SetupResultBuffer,
    Adc_StartGroupConversion, Adc_StopGroupConversion,
};
use crate::mcal::adc_type::{Adc_ReturnType, Adc_StatusType, Adc_ValueGroupType};

const ADC_TEST_GROUP: u8 = 0;
const ADC_12_BIT_MAX: u16 = 4095;
const EXPECTED_PASS_COUNT: u32 = 12;

pub fn run() -> ! {
    let mut driver_result_buffer: Adc_ValueGroupType = 0;
    let mut last_raw_value: Adc_ValueGroupType = 0;
    let mut passed_count: u32 = 0;
    let mut failed_count: u32 = 0;
    let mut test_done = false;

    let null_setup_return =
        Adc_SetupResultBuffer(ADC_TEST_GROUP, core::ptr::null_mut());
    if null_setup_return == Adc_ReturnType::ADC_E_NOT_OK {
        passed_count = passed_count.wrapping_add(1);
    } else {
        failed_count = failed_count.wrapping_add(1);
    }

    let start_without_buffer_return = Adc_StartGroupConversion(ADC_TEST_GROUP);
    if start_without_buffer_return == Adc_ReturnType::ADC_E_NOT_OK {
        passed_count = passed_count.wrapping_add(1);
    } else {
        failed_count = failed_count.wrapping_add(1);
    }

    if Adc_GetGroupStatus(ADC_TEST_GROUP) == Some(Adc_StatusType::ADC_IDLE) {
        passed_count = passed_count.wrapping_add(1);
    } else {
        failed_count = failed_count.wrapping_add(1);
    }

    let setup_return = Adc_SetupResultBuffer(ADC_TEST_GROUP, &mut driver_result_buffer);
    if setup_return == Adc_ReturnType::ADC_E_OK {
        passed_count = passed_count.wrapping_add(1);
    } else {
        failed_count = failed_count.wrapping_add(1);
    }

    let first_start_return = Adc_StartGroupConversion(ADC_TEST_GROUP);
    if first_start_return == Adc_ReturnType::ADC_E_OK
        && Adc_GetGroupStatus(ADC_TEST_GROUP) == Some(Adc_StatusType::ADC_BUSY)
    {
        passed_count = passed_count.wrapping_add(1);
    } else {
        failed_count = failed_count.wrapping_add(1);
    }

    Adc_StopGroupConversion(ADC_TEST_GROUP);
    if Adc_GetGroupStatus(ADC_TEST_GROUP) == Some(Adc_StatusType::ADC_IDLE) {
        passed_count = passed_count.wrapping_add(1);
    } else {
        failed_count = failed_count.wrapping_add(1);
    }

    // A pending result from the aborted conversion must not complete the group.
    Adc_MainFunction_Handling();
    if Adc_GetGroupStatus(ADC_TEST_GROUP) == Some(Adc_StatusType::ADC_IDLE) {
        passed_count = passed_count.wrapping_add(1);
    } else {
        failed_count = failed_count.wrapping_add(1);
    }

    // This also proves that StopGroupConversion preserved the registered buffer.
    let restart_return = Adc_StartGroupConversion(ADC_TEST_GROUP);
    if restart_return == Adc_ReturnType::ADC_E_OK
        && Adc_GetGroupStatus(ADC_TEST_GROUP) == Some(Adc_StatusType::ADC_BUSY)
    {
        passed_count = passed_count.wrapping_add(1);
    } else {
        failed_count = failed_count.wrapping_add(1);
    }

    loop {
        if !test_done {
            Adc_MainFunction_Handling();

            if Adc_GetGroupStatus(ADC_TEST_GROUP) == Some(Adc_StatusType::ADC_COMPLETED) {
                passed_count = passed_count.wrapping_add(1);

                let null_read_return =
                    Adc_ReadGroup(ADC_TEST_GROUP, core::ptr::null_mut());
                if null_read_return == Adc_ReturnType::ADC_E_NOT_OK {
                    passed_count = passed_count.wrapping_add(1);
                } else {
                    failed_count = failed_count.wrapping_add(1);
                }

                if Adc_GetGroupStatus(ADC_TEST_GROUP)
                    == Some(Adc_StatusType::ADC_COMPLETED)
                {
                    passed_count = passed_count.wrapping_add(1);
                } else {
                    failed_count = failed_count.wrapping_add(1);
                }

                let read_return = Adc_ReadGroup(ADC_TEST_GROUP, &mut last_raw_value);
                if read_return == Adc_ReturnType::ADC_E_OK
                    && last_raw_value <= ADC_12_BIT_MAX
                    && Adc_GetGroupStatus(ADC_TEST_GROUP) == Some(Adc_StatusType::ADC_IDLE)
                {
                    passed_count = passed_count.wrapping_add(1);
                } else {
                    failed_count = failed_count.wrapping_add(1);
                }

                test_done = true;
            }
        }

        let group_status = Adc_GetGroupStatus(ADC_TEST_GROUP);
        core::hint::black_box(last_raw_value);
        core::hint::black_box(passed_count);
        core::hint::black_box(failed_count);
        core::hint::black_box(test_done);
        core::hint::black_box(group_status);
        core::hint::black_box(EXPECTED_PASS_COUNT);
    }
}
