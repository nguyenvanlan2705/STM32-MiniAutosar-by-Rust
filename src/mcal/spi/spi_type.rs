#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use crate::mcal::dio::dio_type::Dio_ChannelType;
use crate::mcal::spi::spi_internal_type::{
    SPIBaudRatePrescalerType, SPIClockPhaseType, SPIClockPolarityType, SPIDataFrameFormatType,
    SPIFrameFormatType, SPIFrameModeType, SPIModeType, SPINSSControlType,
};
use crate::register::gpio_type::Dio_LevelType;
use crate::register::spi_type::SPINumberType;

pub type Spi_ChannelType = u8;
pub type Spi_DataBufferType = u8;
pub type Spi_NumberOfDataType = u16;
pub type Spi_JobType = u8;
pub type Spi_SequenceType = u8;
pub type Spi_HWUnitType = SPINumberType;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spi_ReturnType {
    SPI_E_OK,
    SPI_E_NOT_OK,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spi_AsyncModeType {
    SPI_ASYNC_MODE_INTERRUPT,
    SPI_ASYNC_MODE_POLLING,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spi_InitStatusType {
    SPI_UNINIT,
    SPI_INIT,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spi_StatusType {
    SPI_UNINIT,
    SPI_IDLE,
    SPI_BUSY,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spi_JobResultType {
    SPI_JOB_OK,
    SPI_JOB_PENDING,
    SPI_JOB_FAILED,
    SPI_JOB_QUEUED,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spi_SeqResultType {
    SPI_SEQ_OK,
    SPI_SEQ_PENDING,
    SPI_SEQ_FAILED,
    SPI_SEQ_CANCELLED,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spi_ChannelResultType {
    SPI_CH_OK,
    SPI_CH_PENDING,
    SPI_CH_FAILED,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spi_BufferChannelType {
    SPI_IB,
    SPI_EB,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spi_BufferType {
    pub src_ptr: *const Spi_DataBufferType,
    pub dest_ptr: *mut Spi_DataBufferType,
    pub length: Spi_NumberOfDataType,
}

#[derive(Debug, Clone, Copy)]
pub struct Spi_EBChannelBufferConfigType {
    pub channel_id: Spi_ChannelType,
    pub buffer: Spi_BufferType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spi_ChannelConfigType {
    pub channel_id: Spi_ChannelType,
    pub data_length: Spi_NumberOfDataType,
    pub ib_buffer_index: Option<usize>, // Index for internal buffer, if applicable
    pub default_data: u32,
    pub channel_type: Spi_BufferChannelType,
    /* Data characteristics:
    MSB/LSB - bit[7], Data width - bit[6:0] */
    pub data_characteristics: u8,
}
pub struct Spi_ChannelConfigSet {
    pub channels: &'static [Spi_ChannelConfigType],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spi_HwUnitConfig {
    pub spi_number: Spi_HWUnitType,
    pub mode: SPIModeType,
    pub clock_polarity: SPIClockPolarityType,
    pub clock_phase: SPIClockPhaseType,
    pub data_frame_format: SPIDataFrameFormatType,
    pub baud_rate_prescaler: SPIBaudRatePrescalerType,
    pub frame_format: SPIFrameFormatType,
    pub frame_mode: SPIFrameModeType,
    pub crc_enabled: bool,
    pub nss_control: SPINSSControlType,
    pub async_mode: Spi_AsyncModeType,
}
pub struct Spi_HwUnitConfigSet {
    pub hw_units: &'static [Spi_HwUnitConfig],
}
#[derive(Debug, Clone, Copy)]
pub struct Spi_JobConfigType {
    pub job_id: Spi_JobType,
    pub channel_refs: &'static [Spi_ChannelType],
    pub priority: u8,
    pub hw_unit_ref: Spi_HWUnitType,
    pub cs_channel: Option<Dio_ChannelType>, // Optional chip select channel
    pub cs_active_level: Dio_LevelType,      // Active level for chip select
    pub job_notification: Option<fn()>,
}

pub struct Spi_JobConfigSet {
    pub jobs: &'static [Spi_JobConfigType],
}
#[derive(Debug, Clone, Copy)]
pub struct Spi_SequenceConfigType {
    pub sequence_id: Spi_SequenceType,
    pub job_refs: &'static [Spi_JobType],
    pub interruptible: bool,
    pub sequence_notification: Option<fn()>,
}
pub struct Spi_SequenceConfigSet {
    pub sequences: &'static [Spi_SequenceConfigType],
}

#[derive(Debug, Clone, Copy)]
pub struct Spi_GeneralConfigType {
    pub max_job_priority: u8,
    pub max_sequence_priority: u8,
    pub mainfunction_period_ms: u32,
    pub spi_cancel_enabled: bool,
    pub spi_version_info_api: bool,
    pub spi_dev_error_detect: bool,
    pub spi_interruptible_seq_allowed: bool,
}
#[derive(Debug, Clone, Copy)]
pub struct Spi_ConfigType {
    pub channel_configs: &'static [Spi_ChannelConfigType],
    pub job_configs: &'static [Spi_JobConfigType],
    pub sequence_configs: &'static [Spi_SequenceConfigType],
    pub hw_unit_configs: &'static [Spi_HwUnitConfig],
    pub general_config: Spi_GeneralConfigType,
}

#[derive(Debug, Clone, Copy)]
pub struct Spi_HwUnitStateType {
    pub status: Spi_StatusType,
    pub current_channel: Option<Spi_ChannelType>,
    pub current_job: Option<Spi_JobType>,
    pub current_sequence: Option<Spi_SequenceType>,
}

#[derive(Debug, Clone, Copy)]
pub enum Spi_AsyncByteState {
    SPI_BYTE_IDLE,
    SPI_BYTE_STARTED,
}
#[derive(Debug, Clone, Copy)]
pub struct Spi_AsyncRuntime {
    pub active_sequence: Option<Spi_SequenceType>,
    pub job_index: usize,
    pub channel_index: usize,
    pub byte_index: usize,
    pub byte_state: Spi_AsyncByteState,
    pub rx_byte: u8,
    pub move_counter: u16,
    pub move_counter_limit: u16,
    pub wait_counter: u16,
    pub wait_counter_limit: u16,
}

#[derive(Debug, Clone, Copy)]
pub struct Spi_SequenceQueueNode {
    pub sequence_id: Spi_SequenceType,
}
