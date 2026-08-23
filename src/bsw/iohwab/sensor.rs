#![allow(non_snake_case)]
#![allow(dead_code)]

use crate::bsw::cfg::iohwab_sensor_cfg::{SENSOR_CONFIG, SENSOR_COUNT};
use crate::bsw::iohwab::iohwab_type::{
    IoHwAb_ReturnType, IoHwAb_SensorConfig, SensorStatusType, SensorType,
};
use crate::mcal::adc::adc::{Adc_GetGroupStatus, Adc_ReadGroup, Adc_SetupResultBuffer, Adc_StartGroupConversion};
use crate::mcal::adc_type::{Adc_ReturnType, Adc_StatusType};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, Ordering};

static SENSOR_VALUE_TABLE: [AtomicU16; SENSOR_COUNT] = [const { AtomicU16::new(0) }; SENSOR_COUNT];
static SENSOR_BUFFER_CONFIGURED: [AtomicBool; SENSOR_COUNT] =
    [const { AtomicBool::new(false) }; SENSOR_COUNT];
static mut ADC_RESULT_BUFFER: [u16; SENSOR_COUNT] = [0; SENSOR_COUNT];

static SENSOR_STATUS_TABLE: [AtomicU8; SENSOR_COUNT] =
    [const { AtomicU8::new(SensorStatusType::SENSOR_IDLE as u8) }; SENSOR_COUNT];

fn iohwab_save_sensor_value_by_index(index: usize, value: u16) {
    SENSOR_VALUE_TABLE[index].store(value, Ordering::Relaxed);
}
fn iohwab_get_sensor_value_by_index(index: usize) -> u16 {
    SENSOR_VALUE_TABLE[index].load(Ordering::Relaxed)
}
fn iohwab_get_sensor_cfg(sensor: SensorType) -> Option<&'static IoHwAb_SensorConfig> {
    let mut index = 0;
    while index < SENSOR_CONFIG.len() {
        let config = &SENSOR_CONFIG[index];
        if config.sensor_id == sensor {
            return Some(config);
        }
        index += 1;
    }
    None
}
fn iohwab_get_sensor_index(sensor: SensorType) -> Option<usize> {
    let mut index = 0;
    while index < SENSOR_CONFIG.len() {
        if SENSOR_CONFIG[index].sensor_id == sensor {
            return Some(index);
        }
        index += 1;
    }
    None
}
fn sensor_set_status_by_index(index: usize, status: SensorStatusType) {
    SENSOR_STATUS_TABLE[index].store(status as u8, Ordering::Relaxed);
}

fn sensor_get_status_by_index(index: usize) -> SensorStatusType {
    match SENSOR_STATUS_TABLE[index].load(Ordering::Relaxed) {
        0 => SensorStatusType::SENSOR_IDLE,
        1 => SensorStatusType::SENSOR_CONVERTING,
        2 => SensorStatusType::SENSOR_COMPLETE,
        3 => SensorStatusType::SENSOR_ERROR,
        _ => SensorStatusType::SENSOR_ERROR, // Mặc định là lỗi nếu giá trị không hợp lệ
    }
}

fn iohwab_adc_error_recovery_procedure(index: usize) {
    sensor_set_status_by_index(index, SensorStatusType::SENSOR_IDLE);
}
fn iohwab_sensor_start_measurement(sensor: SensorType) {
    let cfg = iohwab_get_sensor_cfg(sensor);
    if let Some(cfg) = cfg {
        let status = sensor_get_status_by_index(cfg.index);
        if status == SensorStatusType::SENSOR_CONVERTING {
            // if the sensor is already converting, we can choose to ignore or handle it differently
            return;
        }
        if status == SensorStatusType::SENSOR_ERROR {
            // If the sensor is in error state, we can choose to reset it or handle it differently
            iohwab_adc_error_recovery_procedure(cfg.index);
        }
        if !SENSOR_BUFFER_CONFIGURED[cfg.index].load(Ordering::Acquire) {
            let buffer = unsafe { core::ptr::addr_of_mut!(ADC_RESULT_BUFFER[cfg.index]) };
            if Adc_SetupResultBuffer(cfg.adc_group, buffer) != Adc_ReturnType::ADC_E_OK {
                sensor_set_status_by_index(cfg.index, SensorStatusType::SENSOR_ERROR);
                return;
            }
            SENSOR_BUFFER_CONFIGURED[cfg.index].store(true, Ordering::Release);
        }
        if Adc_StartGroupConversion(cfg.adc_group) == Adc_ReturnType::ADC_E_OK {
            sensor_set_status_by_index(cfg.index, SensorStatusType::SENSOR_CONVERTING);
        } else {
            sensor_set_status_by_index(cfg.index, SensorStatusType::SENSOR_ERROR);
        }
    }
}

// Main function to be called periodically to handle sensor state transitions
fn iohwab_sensor_poll_measurement(sensor: SensorType) {
    if let Some(cfg) = iohwab_get_sensor_cfg(sensor) {
        let index = cfg.index;
        let status = sensor_get_status_by_index(index);
        if status == SensorStatusType::SENSOR_CONVERTING {
            match Adc_GetGroupStatus(cfg.adc_group) {
                Some(Adc_StatusType::ADC_COMPLETED)
                | Some(Adc_StatusType::ADC_STREAM_COMPLETED) => {
                    let mut data: u16 = 0xffff;
                    if Adc_ReadGroup(cfg.adc_group, &mut data)
                    == Adc_ReturnType::ADC_E_OK {
                        iohwab_save_sensor_value_by_index(index, data);
                        sensor_set_status_by_index(index, SensorStatusType::SENSOR_COMPLETE);
                    }
                    else{
                        sensor_set_status_by_index(index, SensorStatusType::SENSOR_ERROR);
                    }
                }
                Some(Adc_StatusType::ADC_BUSY) => {}
                _ => sensor_set_status_by_index(index, SensorStatusType::SENSOR_ERROR),
            }
        }
    }
}

pub fn iohwab_sensor_mainfunction() {
    let mut index = 0;
    while index < SENSOR_CONFIG.len() {
        let cfg = &SENSOR_CONFIG[index];
        let status = sensor_get_status_by_index(cfg.index);
        match status {
            SensorStatusType::SENSOR_IDLE => {
                iohwab_sensor_start_measurement(cfg.sensor_id);
            }
            SensorStatusType::SENSOR_CONVERTING => {
                iohwab_sensor_poll_measurement(cfg.sensor_id);
            }
            SensorStatusType::SENSOR_COMPLETE => {
                // Do nothing.
                // App/IoIf will read latest value.
            }
            SensorStatusType::SENSOR_ERROR => {
                iohwab_adc_error_recovery_procedure(cfg.index);
            }
        }
        index += 1;
    }
}
pub fn iohwab_sensor_read_latest_value(sensor: SensorType, data: &mut u16) -> IoHwAb_ReturnType {
    let index = iohwab_get_sensor_index(sensor);
    if let Some(index) = index {
        let status = sensor_get_status_by_index(index);
        if status == SensorStatusType::SENSOR_COMPLETE {
            *data = iohwab_get_sensor_value_by_index(index);
            sensor_set_status_by_index(index, SensorStatusType::SENSOR_IDLE);
            return IoHwAb_ReturnType::IOHWAB_E_OK;
        } else {
            return IoHwAb_ReturnType::IOHWAB_E_NOT_OK;
        }
    } else {
        return IoHwAb_ReturnType::IOHWAB_E_NOT_OK;
    }
}
