#![allow(dead_code)]

use crate::mcal::adc_type::{Adc_InternalReturnType};
use crate::register::adc::{
    r_adc_is_conversion_complete, r_adc_read_data, r_adc_set_channel,
    r_adc_single_conversion_start, r_adc_abort_conversion, r_adc_enable
};

//Function to avoid stuck in while loop if ADC is not ready
pub fn adc_wait_for_conversion_complete(timeout: u32) -> bool {
    let mut count = 0;
    while !r_adc_is_conversion_complete() {
        if count >= timeout {
            return false;
        }
        count += 1;
    }
    true
}
pub fn adc_start_single_conversion(channel: u8) {
    r_adc_set_channel(channel);
    r_adc_single_conversion_start();
}
pub fn adc_start_configured_group() {
    r_adc_single_conversion_start();
}

pub fn adc_convert_complete() -> Adc_InternalReturnType {
    if !adc_wait_for_conversion_complete(1000) {
        return Adc_InternalReturnType::ADC_INTERNAL_E_TIMEOUT;
    }
    Adc_InternalReturnType::ADC_INTERNAL_E_OK
}
// Function to read ADC value for a specific channel
pub fn adc_read_conversion_result(data: &mut u16) -> Adc_InternalReturnType {
    *data = r_adc_read_data();
    Adc_InternalReturnType::ADC_INTERNAL_E_OK
}

// Non-blocking function to check if ADC conversion is complete
pub fn adc_is_conversion_complete() -> Adc_InternalReturnType {
    if r_adc_is_conversion_complete() {
        Adc_InternalReturnType::ADC_INTERNAL_E_OK
    } else {
        Adc_InternalReturnType::ADC_INTERNAL_E_NOT_OK
    }
}

pub fn adc_abort_active_conversion() {
    r_adc_abort_conversion();

    // Keep ADC initialized so the next StartGroupConversion can run
    // without requiring Adc_Init again.
    r_adc_enable();
}
