#![allow(dead_code)]

use crate::app::test_scenarios::spi_interruptible_preempt::spi_job0_notification_preemptible;
use crate::mcal::dio::dio_type::Dio_ChannelType;
use crate::mcal::spi::spi_internal_type::{
    SPIBaudRatePrescalerType, SPIClockPhaseType, SPIClockPolarityType, SPIDataFrameFormatType,
    SPIFrameFormatType, SPIFrameModeType, SPIMasterStatus, SPIModeType, SPINSSControlType,
};
use crate::mcal::spi::spi_type::{
    Spi_AsyncByteState, Spi_AsyncModeType, Spi_AsyncRuntime, Spi_BufferChannelType, Spi_BufferType,
    Spi_ChannelConfigSet, Spi_ChannelConfigType, Spi_ChannelResultType, Spi_ChannelType,
    Spi_ConfigType, Spi_EBChannelBufferConfigType, Spi_GeneralConfigType, Spi_HwUnitConfig,
    Spi_HwUnitConfigSet, Spi_HwUnitStateType, Spi_InitStatusType, Spi_JobConfigSet,
    Spi_JobConfigType, Spi_JobResultType, Spi_JobType, Spi_SeqResultType, Spi_SequenceConfigSet,
    Spi_SequenceConfigType, Spi_SequenceQueueNode, Spi_SequenceType, Spi_StatusType,
};
use crate::register::gpio_type::Dio_LevelType;
use crate::register::spi_type::SPINumberType;
use core::sync::atomic::{AtomicBool, AtomicU8};

pub const SPI_INTERNAL_HW_UNIT_COUNT: usize = 3;

// SPI TX Data Array
pub static SPI_TX_DATA: [AtomicU8; SPI_INTERNAL_HW_UNIT_COUNT] =
    [AtomicU8::new(0), AtomicU8::new(0), AtomicU8::new(0)];
pub static SPI_RX_DATA: [AtomicU8; SPI_INTERNAL_HW_UNIT_COUNT] =
    [AtomicU8::new(0), AtomicU8::new(0), AtomicU8::new(0)];
pub static SPI_MASTER_STATUS: [AtomicU8; SPI_INTERNAL_HW_UNIT_COUNT] = [
    AtomicU8::new(SPIMasterStatus::SPI_MASTER_IDLE as u8),
    AtomicU8::new(SPIMasterStatus::SPI_MASTER_IDLE as u8),
    AtomicU8::new(SPIMasterStatus::SPI_MASTER_IDLE as u8),
];

/* AUTOSAR CONFIGURATION  */
pub static mut SPI_CONFIG_PTR: Option<&'static Spi_ConfigType> = None;

pub const SPI_NUMBER_OF_HW_UNITS: usize = 3;
pub const SPI_CHANNEL_COUNT: usize = 9; // Total number of SPI channels
pub const SPI_JOB_COUNT: usize = 3; // Total number of SPI jobs
pub const SPI_SEQUENCE_COUNT: usize = 4; // Total number of SPI sequences
pub const SPI_EB_CHANNEL_COUNT: usize = 3; // Total number of SPI channels for external buffer
pub const SPI_IB_CHANNEL_COUNT: usize = 6; // Total number of SPI channels for internal buffer

pub const SPI1_CHANNEL_CMD: Spi_ChannelType = 0;
pub const SPI1_CHANNEL_ADDR: Spi_ChannelType = 1;
pub const SPI1_CHANNEL_DATA: Spi_ChannelType = 2;
pub const SPI2_CHANNEL_CMD: Spi_ChannelType = 3;
pub const SPI2_CHANNEL_ADDR: Spi_ChannelType = 4;
pub const SPI2_CHANNEL_DATA: Spi_ChannelType = 5;
pub const SPI3_CHANNEL_CMD: Spi_ChannelType = 6;
pub const SPI3_CHANNEL_ADDR: Spi_ChannelType = 7;
pub const SPI3_CHANNEL_DATA: Spi_ChannelType = 8;

pub const SPI_JOB_0: Spi_JobType = 0;
pub const SPI_JOB_1: Spi_JobType = 1;
pub const SPI_JOB_2: Spi_JobType = 2;

pub const SPI_SEQUENCE_0: Spi_SequenceType = 0;
pub const SPI_SEQUENCE_1: Spi_SequenceType = 1;
pub const SPI_SEQUENCE_2: Spi_SequenceType = 2;
pub const SPI_SEQUENCE_3: Spi_SequenceType = 3;

pub const SPI_JOB_0_CHANNEL_REFS: &[Spi_ChannelType] =
    &[SPI1_CHANNEL_CMD, SPI1_CHANNEL_ADDR, SPI1_CHANNEL_DATA];
pub const SPI_JOB_1_CHANNEL_REFS: &[Spi_ChannelType] =
    &[SPI2_CHANNEL_CMD, SPI2_CHANNEL_ADDR, SPI2_CHANNEL_DATA];
pub const SPI_JOB_2_CHANNEL_REFS: &[Spi_ChannelType] =
    &[SPI3_CHANNEL_CMD, SPI3_CHANNEL_ADDR, SPI3_CHANNEL_DATA];
pub const SPI_SEQUENCE_0_JOB_REFS: &[Spi_JobType] = &[SPI_JOB_0, SPI_JOB_1];
pub const SPI_SEQUENCE_1_JOB_REFS: &[Spi_JobType] = &[SPI_JOB_0];
pub const SPI_SEQUENCE_2_JOB_REFS: &[Spi_JobType] = &[SPI_JOB_1];
pub const SPI_SEQUENCE_3_JOB_REFS: &[Spi_JobType] = &[SPI_JOB_2];

pub static mut SPI_GLOBAL_STATUS: Spi_StatusType = Spi_StatusType::SPI_UNINIT; // Global status for SPI driver, can be used for error handling or state tracking
pub static mut SPI_INITIALED: Spi_InitStatusType = Spi_InitStatusType::SPI_UNINIT; // Initialization status for SPI driver, can be used to check if the driver is initialized
pub static mut SPI_ASYNC_MODE: Option<Spi_AsyncModeType> = None; // Asynchronous mode for SPI driver, can be used to configure the driver for interrupt or polling mode

pub static SPI_IS_ERROR: AtomicBool = AtomicBool::new(false); // Flag to indicate if an error has occurred in the SPI driver
pub static mut SPI_IB_TX_BUFFER: [[AtomicU8; 16]; SPI_IB_CHANNEL_COUNT] =
    [const { [const { AtomicU8::new(0) }; 16] }; SPI_IB_CHANNEL_COUNT]; // Internal buffer for SPI channels, can be used for data transfer
pub static mut SPI_IB_RX_BUFFER: [[AtomicU8; 16]; SPI_IB_CHANNEL_COUNT] =
    [const { [const { AtomicU8::new(0) }; 16] }; SPI_IB_CHANNEL_COUNT]; // Internal buffer for SPI channels, can be used for data transfer
pub static SPI_IB_LENGTH: [AtomicU8; SPI_IB_CHANNEL_COUNT] =
    [const { AtomicU8::new(0) }; SPI_IB_CHANNEL_COUNT]; // Length of data for each SPI channel, can be used for data transfer
pub static mut SPI_EB_CHANNEL_BUFFER: [Spi_EBChannelBufferConfigType; SPI_EB_CHANNEL_COUNT] = [
    Spi_EBChannelBufferConfigType {
        channel_id: SPI2_CHANNEL_CMD, // SPI2_CHANNEL_CMD
        buffer: Spi_BufferType {
            src_ptr: core::ptr::null(),
            dest_ptr: core::ptr::null_mut(),
            length: 0,
        },
    },
    Spi_EBChannelBufferConfigType {
        channel_id: SPI2_CHANNEL_ADDR, // SPI2_CHANNEL_ADDR
        buffer: Spi_BufferType {
            src_ptr: core::ptr::null(),
            dest_ptr: core::ptr::null_mut(),
            length: 0,
        },
    },
    Spi_EBChannelBufferConfigType {
        channel_id: SPI2_CHANNEL_DATA, // SPI2_CHANNEL_DATA
        buffer: Spi_BufferType {
            src_ptr: core::ptr::null(),
            dest_ptr: core::ptr::null_mut(),
            length: 0,
        },
    },
]; // External buffer for SPI channels, can be used for data transfer

pub static mut SPI_CHANNEL_RESULT: [AtomicU8; SPI_CHANNEL_COUNT] = [
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
    AtomicU8::new(Spi_ChannelResultType::SPI_CH_FAILED as u8),
]; // Status for each SPI channel, can be used for error handling or state tracking
pub static mut SPI_JOBS_RESULTS: [AtomicU8; SPI_JOB_COUNT] = [
    AtomicU8::new(Spi_JobResultType::SPI_JOB_FAILED as u8),
    AtomicU8::new(Spi_JobResultType::SPI_JOB_FAILED as u8),
    AtomicU8::new(Spi_JobResultType::SPI_JOB_FAILED as u8),
]; // Results of SPI jobs, can be used for job completion status
pub static mut SPI_SEQUENCES_RESULTS: [AtomicU8; SPI_SEQUENCE_COUNT] =
    [const { AtomicU8::new(Spi_SeqResultType::SPI_SEQ_PENDING as u8) }; SPI_SEQUENCE_COUNT]; // Results of SPI sequences, can be used for sequence completion status

pub static mut SPI_HW_UNIT_STATES: [Spi_HwUnitStateType; SPI_NUMBER_OF_HW_UNITS] = [
    Spi_HwUnitStateType {
        status: Spi_StatusType::SPI_UNINIT,
        current_channel: None,
        current_job: None,
        current_sequence: None,
    },
    Spi_HwUnitStateType {
        status: Spi_StatusType::SPI_UNINIT,
        current_channel: None,
        current_job: None,
        current_sequence: None,
    },
    Spi_HwUnitStateType {
        status: Spi_StatusType::SPI_UNINIT,
        current_channel: None,
        current_job: None,
        current_sequence: None,
    },
];

pub const SPI_CHANNEL_CONFIG: Spi_ChannelConfigSet = Spi_ChannelConfigSet {
    channels: &[
        // SPI1 Channel
        Spi_ChannelConfigType {
            channel_id: SPI1_CHANNEL_CMD,
            data_length: 1,           // 1 byte for command
            ib_buffer_index: Some(0), // Index for internal buffer
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_IB,
            data_characteristics: 0x00, // MSB first, 8-bit data
        },
        // SPI1 Channel
        Spi_ChannelConfigType {
            channel_id: SPI1_CHANNEL_ADDR,
            data_length: 1,           // 1 byte for address
            ib_buffer_index: Some(1), // Index for internal buffer
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_IB,
            data_characteristics: 0x00, // MSB first, 8-bit data
        },
        // SPI1 Channel
        Spi_ChannelConfigType {
            channel_id: SPI1_CHANNEL_DATA,
            data_length: 8,           // 8 bytes for data
            ib_buffer_index: Some(2), // Index for internal buffer
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_IB,
            data_characteristics: 0x00, // MSB first, 8-bit data //
        },
        // SPI2 Channel
        Spi_ChannelConfigType {
            channel_id: SPI2_CHANNEL_CMD,
            data_length: 1,
            ib_buffer_index: None, // No internal buffer for SPI2 channels, using external buffer
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_EB,
            data_characteristics: 0x00, // MSB first, 8-bit data
        },
        // SPI2 Channel
        Spi_ChannelConfigType {
            channel_id: SPI2_CHANNEL_ADDR,
            data_length: 1,        // 1 byte for address
            ib_buffer_index: None, // No internal buffer for SPI2 channels, using external buffer
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_EB,
            data_characteristics: 0x00, // MSB first, 8-bit data
        },
        // SPI2 Channel
        Spi_ChannelConfigType {
            channel_id: SPI2_CHANNEL_DATA,
            data_length: 8,        // 8 bytes for data
            ib_buffer_index: None, // No internal buffer for SPI2 channels, using external buffer
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_EB,
            data_characteristics: 0x00, // MSB first, 8-bit data
        },
        // SPI3 Channel
        Spi_ChannelConfigType {
            channel_id: SPI3_CHANNEL_CMD,
            data_length: 1,
            ib_buffer_index: Some(3),
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_IB,
            data_characteristics: 0x00, // MSB first, 8-bit data
        },
        // SPI3 Channel
        Spi_ChannelConfigType {
            channel_id: SPI3_CHANNEL_ADDR,
            data_length: 1,
            ib_buffer_index: Some(4),
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_IB,
            data_characteristics: 0x00, // MSB first, 8-bit data
        },
        // SPI3 Channel
        Spi_ChannelConfigType {
            channel_id: SPI3_CHANNEL_DATA,
            data_length: 8,
            ib_buffer_index: Some(5),
            default_data: 0x00,
            channel_type: Spi_BufferChannelType::SPI_IB,
            data_characteristics: 0x00, // MSB first, 8-bit data
        },
    ],
};
pub static mut SPI_ASYNC_RUNTIME: [Spi_AsyncRuntime; SPI_SEQUENCE_COUNT] = [Spi_AsyncRuntime {
    active_sequence: None,
    job_index: 0,
    channel_index: 0,
    byte_index: 0,
    byte_state: Spi_AsyncByteState::SPI_BYTE_IDLE,
    rx_byte: 0,
    move_counter: 0,
    move_counter_limit: 20,
    wait_counter: 0,
    wait_counter_limit: 10,
}; SPI_SEQUENCE_COUNT];

// Queue for asynchronous SPI sequences, can be used for managing multiple sequences
pub static mut SPI_SEQUENCE_QUEUE: [Spi_SequenceQueueNode; SPI_SEQUENCE_COUNT] =
    [Spi_SequenceQueueNode {
        sequence_id: 0xff, // Invalid sequence ID to indicate an empty queue
    }; SPI_SEQUENCE_COUNT];

pub const SPI_HW_UNIT_CONFIG: Spi_HwUnitConfigSet = Spi_HwUnitConfigSet {
    hw_units: &[
        Spi_HwUnitConfig {
            spi_number: SPINumberType::SPI1,
            mode: SPIModeType::SPI_MODE_MASTER,
            clock_polarity: SPIClockPolarityType::SPI_CLOCK_POLARITY_LOW,
            clock_phase: SPIClockPhaseType::SPI_CLOCK_PHASE_1EDGE,
            data_frame_format: SPIDataFrameFormatType::SPI_8BIT,
            baud_rate_prescaler: SPIBaudRatePrescalerType::SPI_BAUDRATEPRESCALER_256,
            frame_format: SPIFrameFormatType::SPI_MSB_FIRST,
            frame_mode: SPIFrameModeType::SPI_FRAME_MOTOROLA,
            crc_enabled: false,
            nss_control: SPINSSControlType::SPI_NSS_SOFTWARE,
            async_mode: Spi_AsyncModeType::SPI_ASYNC_MODE_POLLING,
        },
        Spi_HwUnitConfig {
            spi_number: SPINumberType::SPI2,
            mode: SPIModeType::SPI_MODE_MASTER,
            clock_polarity: SPIClockPolarityType::SPI_CLOCK_POLARITY_LOW,
            clock_phase: SPIClockPhaseType::SPI_CLOCK_PHASE_1EDGE,
            data_frame_format: SPIDataFrameFormatType::SPI_8BIT,
            baud_rate_prescaler: SPIBaudRatePrescalerType::SPI_BAUDRATEPRESCALER_256,
            frame_format: SPIFrameFormatType::SPI_MSB_FIRST,
            frame_mode: SPIFrameModeType::SPI_FRAME_MOTOROLA,
            crc_enabled: false,
            nss_control: SPINSSControlType::SPI_NSS_SOFTWARE,
            async_mode: Spi_AsyncModeType::SPI_ASYNC_MODE_POLLING,
        },
        Spi_HwUnitConfig {
            spi_number: SPINumberType::SPI3,
            mode: SPIModeType::SPI_MODE_MASTER,
            clock_polarity: SPIClockPolarityType::SPI_CLOCK_POLARITY_LOW,
            clock_phase: SPIClockPhaseType::SPI_CLOCK_PHASE_1EDGE,
            data_frame_format: SPIDataFrameFormatType::SPI_8BIT,
            baud_rate_prescaler: SPIBaudRatePrescalerType::SPI_BAUDRATEPRESCALER_256,
            frame_format: SPIFrameFormatType::SPI_MSB_FIRST,
            frame_mode: SPIFrameModeType::SPI_FRAME_MOTOROLA,
            crc_enabled: false,
            nss_control: SPINSSControlType::SPI_NSS_SOFTWARE,
            async_mode: Spi_AsyncModeType::SPI_ASYNC_MODE_POLLING,
        },
    ],
};

pub const SPI_JOB_CONFIG: Spi_JobConfigSet = Spi_JobConfigSet {
    jobs: &[
        Spi_JobConfigType {
            job_id: SPI_JOB_0,
            channel_refs: SPI_JOB_0_CHANNEL_REFS,
            priority: 1,
            hw_unit_ref: SPINumberType::SPI1,
            cs_active_level: Dio_LevelType::LOW,
            cs_channel: Some(Dio_ChannelType::Mcp2515Cs_1),
            job_notification: Some(spi_job0_notification_preemptible),
        },
        Spi_JobConfigType {
            job_id: SPI_JOB_1,
            channel_refs: SPI_JOB_1_CHANNEL_REFS,
            priority: 2,
            hw_unit_ref: SPINumberType::SPI2,
            cs_active_level: Dio_LevelType::LOW,
            cs_channel: Some(Dio_ChannelType::Mcp2515Cs_2),
            job_notification: None,
        },
        Spi_JobConfigType {
            job_id: SPI_JOB_2,
            channel_refs: SPI_JOB_2_CHANNEL_REFS,
            priority: 3,
            hw_unit_ref: SPINumberType::SPI3,
            cs_active_level: Dio_LevelType::LOW,
            cs_channel: Some(Dio_ChannelType::Spi3Cs),
            job_notification: None,
        },
    ],
};
pub const SPI_SEQUENCE_CONFIG: Spi_SequenceConfigSet = Spi_SequenceConfigSet {
    sequences: &[
        Spi_SequenceConfigType {
            sequence_id: SPI_SEQUENCE_0,
            job_refs: SPI_SEQUENCE_0_JOB_REFS,
            interruptible: true,
            sequence_notification: None,
        },
        Spi_SequenceConfigType {
            sequence_id: SPI_SEQUENCE_1,
            job_refs: SPI_SEQUENCE_1_JOB_REFS,
            interruptible: true,
            sequence_notification: None,
        },
        Spi_SequenceConfigType {
            sequence_id: SPI_SEQUENCE_2,
            job_refs: SPI_SEQUENCE_2_JOB_REFS,
            interruptible: true,
            sequence_notification: None,
        },
        Spi_SequenceConfigType {
            sequence_id: SPI_SEQUENCE_3,
            job_refs: SPI_SEQUENCE_3_JOB_REFS,
            interruptible: true,
            sequence_notification: None,
        },
    ],
};

pub const SPI_GENERAL_CONFIG: Spi_GeneralConfigType = Spi_GeneralConfigType {
    max_job_priority: 3,
    mainfunction_period_ms: 10,
    spi_cancel_enabled: true,
    spi_version_info_api: false,
    spi_dev_error_detect: false,
    spi_interruptible_seq_allowed: true,
};

pub const SPI_CONFIG: Spi_ConfigType = Spi_ConfigType {
    channel_configs: SPI_CHANNEL_CONFIG.channels,
    job_configs: SPI_JOB_CONFIG.jobs,
    sequence_configs: SPI_SEQUENCE_CONFIG.sequences,
    hw_unit_configs: SPI_HW_UNIT_CONFIG.hw_units,
    general_config: SPI_GENERAL_CONFIG,
};
