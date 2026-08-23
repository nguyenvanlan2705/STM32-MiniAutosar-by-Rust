#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

/* =============AUTOSAR ADC CONFIGURATION ============= */
use crate::mcal::adc_type::{
    Adc_ChannelConfigType, Adc_ConfigSetType, Adc_GeneralType, Adc_GroupConfigType,
    Adc_HwUnitConfigType, Adc_HwUnitType, Adc_GroupAccessModeType,  Adc_HwTriggerSignalType,
    Adc_ResultAlignmentType, Adc_TriggerSourceType, Adc_GroupConvModeType,  Adc_ConfigType,
    Adc_GroupDataType, Adc_StatusType, Adc_StreamBufferModeType,
};
use core::sync::atomic::{AtomicBool};

pub const ADC_NUMBER_OF_HW_UNITS: usize = 1;
pub const ADC_NUMBER_OF_GROUPS: usize = 1;
pub const ADC_NUMBER_OF_CHANNELS: usize = 1;
pub const ADC_MAX_CHANNELS_PER_GROUP: usize = 16;
pub static ADC_INITIALIZED: AtomicBool = AtomicBool::new(false);
pub static mut ADC_CONFIG_PTR: Option<&'static Adc_ConfigType> = None;
pub static mut ADC_HW_UNIT_ACTIVE_GROUP: [Option<u8>; ADC_NUMBER_OF_HW_UNITS] =
    [None; ADC_NUMBER_OF_HW_UNITS];

pub static mut ADC_GLOBAL_DATA: [Adc_GroupDataType; ADC_NUMBER_OF_GROUPS] = [Adc_GroupDataType {
    grp_status: Adc_StatusType::ADC_IDLE,
    grp_active: None,
    grp_result_buffer: None,
    grp_result_buffer_size: 0,
}];

pub const ADC_GENERAL_CONFIG: Adc_GeneralType = Adc_GeneralType {
    dev_error_detect: true,
    version_info_api: true,
    start_stop_group_api: true,
    read_group_api: true,
    group_notification_capability: true,
    result_alignment: Adc_ResultAlignmentType::ADC_ALIGN_RIGHT,
    mainfunction_period_ms: 10,
};
pub const ADC_HW_UNIT_CONFIGS: [Adc_HwUnitConfigType; ADC_NUMBER_OF_HW_UNITS] = [Adc_HwUnitConfigType {
    hw_unit_id: Adc_HwUnitType::ADC_HW_UNIT_1,
    prescaler: 0,
    resolution: 0,
    data_alignment: Adc_ResultAlignmentType::ADC_ALIGN_RIGHT,
}];

pub const ADC_CHANNEL_CONFIGS: [Adc_ChannelConfigType; ADC_NUMBER_OF_CHANNELS] = [Adc_ChannelConfigType {
    channel_id: 0,
    hw_channel: 8,
    sample_time: 0,
}];
pub const ADC_GROUP_CONFIGS: [Adc_GroupConfigType; ADC_NUMBER_OF_GROUPS] = [Adc_GroupConfigType {
    group_id: 0,
    hw_unit_ref: Adc_HwUnitType::ADC_HW_UNIT_1,
    channel_refs: &[0],
    conversion_mode: Adc_GroupConvModeType::ADC_CONV_MODE_ONESHOT,
    access_mode: Adc_GroupAccessModeType::ADC_ACCESS_MODE_SINGLE,
    stream_num_samples: 1,
    stream_buffer_mode: Adc_StreamBufferModeType::ADC_STREAM_BUFFER_LINEAR,
    trigger_source: Adc_TriggerSourceType::ADC_TRIGG_SRC_SW,
    trigger_edge: Adc_HwTriggerSignalType::ADC_TRIGG_EDGE_RISING,
    notification: None,
}];
pub const ADC_CONFIG_SET: Adc_ConfigSetType = Adc_ConfigSetType {
    hw_units: &ADC_HW_UNIT_CONFIGS,
    groups: &ADC_GROUP_CONFIGS,
    channels: &ADC_CHANNEL_CONFIGS,
};

pub const ADC_CONFIG: Adc_ConfigType = Adc_ConfigType {
    general: &ADC_GENERAL_CONFIG,
    config_set: &ADC_CONFIG_SET,
};
