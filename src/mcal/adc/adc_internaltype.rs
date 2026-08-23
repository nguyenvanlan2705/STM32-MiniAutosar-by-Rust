#![allow(dead_code)]
#![allow(non_camel_case_types)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalReturnType {
    ADC_INTERNAL_E_OK,
    ADC_INTERNAL_E_NOT_OK,
    ADC_INTERNAL_E_TIMEOUT,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ADCResolutionType {
    ADC_INTERNAL_RESOLUTION_12BIT = 0,
    ADC_INTERNAL_RESOLUTION_10BIT = 1,
    ADC_INTERNAL_RESOLUTION_8BIT = 2,
    ADC_INTERNAL_RESOLUTION_6BIT = 3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalAlignmentType {
    ADC_INTERNAL_ALIGNMENT_RIGHT = 0,
    ADC_INTERNAL_ALIGNMENT_LEFT = 1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalModeType {
    ADC_INTERNAL_MODE_SINGLE = 0,
    ADC_INTERNAL_MODE_CONTINUOUS = 1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalTriggerSourceType {
    ADC_INTERNAL_TRIGGER_SOFTWARE = 0,
    ADC_INTERNAL_TRIGGER_TIMER1_CC1 = 1,
    ADC_INTERNAL_TRIGGER_TIMER1_CC2 = 2,
    ADC_INTERNAL_TRIGGER_TIMER1_CC3 = 3,
    ADC_INTERNAL_TRIGGER_TIMER2_CC2 = 4,
    ADC_INTERNAL_TRIGGER_TIMER3_TRGO = 5,
    ADC_INTERNAL_TRIGGER_TIMER4_CC4 = 6,
    ADC_INTERNAL_TRIGGER_EXTI_LINE11 = 7,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalTriggerEdgeType {
    ADC_INTERNAL_TRIGGER_EDGE_RISING = 0,
    ADC_INTERNAL_TRIGGER_EDGE_FALLING = 1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalSequenceType {
    ADC_INTERNAL_SEQUENCE_1 = 0,
    ADC_INTERNAL_SEQUENCE_2 = 1,
    ADC_INTERNAL_SEQUENCE_3 = 2,
    ADC_INTERNAL_SEQUENCE_4 = 3,
    ADC_INTERNAL_SEQUENCE_5 = 4,
    ADC_INTERNAL_SEQUENCE_6 = 5,
    ADC_INTERNAL_SEQUENCE_7 = 6,
    ADC_INTERNAL_SEQUENCE_8 = 7,
    ADC_INTERNAL_SEQUENCE_9 = 8,
    ADC_INTERNAL_SEQUENCE_10 = 9,
    ADC_INTERNAL_SEQUENCE_11 = 10,
    ADC_INTERNAL_SEQUENCE_12 = 11,
    ADC_INTERNAL_SEQUENCE_13 = 12,
    ADC_INTERNAL_SEQUENCE_14 = 13,
    ADC_INTERNAL_SEQUENCE_15 = 14,
    ADC_INTERNAL_SEQUENCE_16 = 15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalChannelType {
    ADC_INTERNAL_CHANNEL_0 = 0,
    ADC_INTERNAL_CHANNEL_1 = 1,
    ADC_INTERNAL_CHANNEL_2 = 2,
    ADC_INTERNAL_CHANNEL_3 = 3,
    ADC_INTERNAL_CHANNEL_4 = 4,
    ADC_INTERNAL_CHANNEL_5 = 5,
    ADC_INTERNAL_CHANNEL_6 = 6,
    ADC_INTERNAL_CHANNEL_7 = 7,
    ADC_INTERNAL_CHANNEL_8 = 8,
    ADC_INTERNAL_CHANNEL_9 = 9,
    ADC_INTERNAL_CHANNEL_10 = 10,
    ADC_INTERNAL_CHANNEL_11 = 11,
    ADC_INTERNAL_CHANNEL_12 = 12,
    ADC_INTERNAL_CHANNEL_13 = 13,
    ADC_INTERNAL_CHANNEL_14 = 14,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalSampleTimeType {
    ADC_INTERNAL_SAMPLE_TIME_3CYCLES = 0,
    ADC_INTERNAL_SAMPLE_TIME_15CYCLES = 1,
    ADC_INTERNAL_SAMPLE_TIME_28CYCLES = 2,
    ADC_INTERNAL_SAMPLE_TIME_56CYCLES = 3,
    ADC_INTERNAL_SAMPLE_TIME_84CYCLES = 4,
    ADC_INTERNAL_SAMPLE_TIME_112CYCLES = 5,
    ADC_INTERNAL_SAMPLE_TIME_144CYCLES = 6,
    ADC_INTERNAL_SAMPLE_TIME_480CYCLES = 7,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalStatusType {
    ADC_INTERNAL_STATUS_IDLE = 0,
    ADC_INTERNAL_STATUS_BUSY = 1,
    ADC_INTERNAL_STATUS_ERROR = 2,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalConversionType {
    ADC_INTERNAL_CONVERSION_REGULAR = 0,
    ADC_INTERNAL_CONVERSION_INJECTED = 1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adc_InternalMethodType {
    POLLING,
    INTERRUPT,
    DMA,
}
