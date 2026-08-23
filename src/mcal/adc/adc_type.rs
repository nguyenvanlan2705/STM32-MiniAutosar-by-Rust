#![allow(dead_code)]
#![allow(non_camel_case_types)]


pub type Adc_ChannelType = u8;
pub type Adc_GroupType = u8;
pub type Adc_ValueGroupType = u16;
pub type Adc_ConversionTimeType = u8;
pub type Adc_SamplingTimeType = u8;
pub type Adc_ResolutionType = u8;
pub type Adc_GroupPriorityType = u8;
pub type Adc_StreamNumSampleType = u8;
pub type Adc_HwTriggerTimerType = u16;
pub type Adc_ResultRegType = u8;
pub type Adc_PrescaleType = u8;
pub type Adc_PowerStateType = u8;
pub type Adc_HwChannelType = u8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_ReturnType {
    ADC_E_OK,
    ADC_E_NOT_OK,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_HwUnitType {
    ADC_HW_UNIT_1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_StatusType {
    ADC_IDLE,
    ADC_BUSY,
    ADC_COMPLETED,
    ADC_STREAM_COMPLETED,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_TriggerSourceType {
    ADC_TRIGG_SRC_SW,
    ADC_TRIGG_SRC_HW,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_PriorityImplementationType {
    ADC_PRIORITY_NONE,
    ADC_PRIORITY_HW,
    ADC_PRIORITY_SW,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_GroupReplacementType {
    ADC_GROUP_REPL_ABORT_RESTART,
    ADC_GROUP_REPL_SUSPEND_RESUME,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_ChannelRangeSelectType{
    ADC_RANGE_UNDER_LOW,
    ADC_RANGE_BETWEEN,
    ADC_RANGE_OVER_HIGH,
    ADC_RANGE_ALWAYS,
    ADC_RANGE_NOT_UNDER_LOW,
    ADC_RANGE_NOT_BETWEEN,
    ADC_RANGE_NOT_OVER_HIGH,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_ResultAlignmentType {
    ADC_ALIGN_RIGHT,
    ADC_ALIGN_LEFT,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_GroupAccessModeType {
    ADC_ACCESS_MODE_SINGLE,
    ADC_ACCESS_MODE_STREAMING,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_GroupConvModeType {
    ADC_CONV_MODE_ONESHOT,
    ADC_CONV_MODE_CONTINUOUS,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_HwTriggerSignalType {
    ADC_TRIGG_EDGE_RISING,
    ADC_TRIGG_EDGE_FALLING,
    ADC_TRIGG_EDGE_BOTH,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_PowerStateRequestResultType{
    ADC_SERVICE_ACCEPTED,
    ADC_NOT_INIT,
    ADC_SEQUENCE_ERROR,
    ADC_HW_FAILURE,
    ADC_POWER_STATE_NOT_SUPP,
    ADC_TRANS_NOT_POSSIBLE,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_StreamBufferModeType {
    ADC_STREAM_BUFFER_LINEAR,
    ADC_STREAM_BUFFER_CIRCULAR,
}

#[derive(Debug, Clone, Copy)]
pub struct Adc_ConfigType {
    pub general: &'static Adc_GeneralType,
    pub config_set: &'static Adc_ConfigSetType,
}
#[derive(Debug, Clone, Copy)]
pub struct Adc_HwUnitConfigType {
    pub hw_unit_id: Adc_HwUnitType,
    pub prescaler: Adc_PrescaleType,
    pub resolution: Adc_ResolutionType,
    pub data_alignment: Adc_ResultAlignmentType,
}
#[derive(Debug, Clone, Copy)]
pub struct Adc_ConfigSetType {
    pub hw_units: &'static [Adc_HwUnitConfigType],
    pub groups: &'static [Adc_GroupConfigType],
    pub channels: &'static [Adc_ChannelConfigType],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adc_GeneralType {
    pub dev_error_detect: bool,
    pub version_info_api: bool,
    pub start_stop_group_api: bool,
    pub read_group_api: bool,
    pub group_notification_capability: bool,
    pub result_alignment: Adc_ResultAlignmentType,
    pub mainfunction_period_ms: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Adc_GroupConfigType {
    pub group_id: Adc_GroupType,
    pub hw_unit_ref: Adc_HwUnitType,
    pub channel_refs: &'static [Adc_ChannelType],
    pub conversion_mode: Adc_GroupConvModeType,
    pub access_mode: Adc_GroupAccessModeType,
    pub stream_num_samples: Adc_StreamNumSampleType,
    pub stream_buffer_mode: Adc_StreamBufferModeType,
    pub trigger_source: Adc_TriggerSourceType,
    pub trigger_edge: Adc_HwTriggerSignalType,
    pub notification: Option<fn()>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adc_ChannelConfigType {
    pub channel_id: Adc_ChannelType,
    pub hw_channel: Adc_HwChannelType,
    pub sample_time: Adc_SamplingTimeType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adc_GroupDataType {
    pub grp_status: Adc_StatusType,
    pub grp_active: Option<Adc_GroupType>,
    pub grp_result_buffer: Option<*mut Adc_ValueGroupType>,
    pub grp_result_buffer_size: usize,
}
