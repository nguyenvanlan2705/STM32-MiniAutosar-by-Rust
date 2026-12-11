#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::bsw::common_type::PduIdType;
use crate::register::bxcan_type::{
    BxCanBitTiming, BxCanControllerNumberType, BxCanFilterFifo, BxCanFilterMode, BxCanFilterScale,
};

pub const BXCAN_STANDARD_ID_MASK: u32 = 0x7FF;
pub const BXCAN_EXTENDED_ID_MASK: u32 = 0x1FFF_FFFF;
pub const BXCAN_STANDARD_ID_SHIFT: u32 = 21;
pub const BXCAN_EXTENDED_ID_SHIFT: u32 = 3;
pub const BXCAN_FILTER_IDE_BIT: u32 = 1 << 2;
pub const BXCAN_FILTER_RTR_BIT: u32 = 1 << 1;

pub type Can_IdType = u32; // CAN Identifier type, can be 11-bit or 29-bit depending on the configuration
pub type Can_HwHandleType = u8; // Hardware handle type, can be used to identify hardware resources

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_HwType {
    pub CanId: Can_IdType,
    pub Hoh: Can_HwHandleType,
    pub ControllerId: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_BaudrateType {
    CAN_1MBPS = 1000000,
    CAN_500KBPS = 500000,
    CAN_250KBPS = 250000,
    CAN_125KBPS = 125000,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_ReturnType {
    CAN_OK,
    CAN_NOT_OK,
    CAN_BUSY,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_ObjectType {
    RECEIVE,
    TRANSMIT,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_HandleType {
    BASIC,
    FULL,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_IdTypeType {
    STANDARD,
    EXTENDED,
    MIXED,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_ControllerStateType {
    CAN_CS_UNINIT,
    CAN_CS_STARTED,
    CAN_CS_STOPPED,
    CAN_CS_SLEEP,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_ErrorStateType {
    CAN_ERRORSTATE_ACTIVE,
    CAN_ERRORSTATE_PASSIVE,
    CAN_ERRORSTATE_BUSOFF,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_TxProcessingType {
    CAN_TX_PROCESSING_POLLING,
    CAN_TX_PROCESSING_INTERRUPT,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_RxProcessingType {
    CAN_RX_PROCESSING_POLLING,
    CAN_RX_PROCESSING_INTERRUPT,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_TxBufferType {
    BUFFER,
    QUEUE,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_RxBufferType {
    FIFO0,
    FIFO1,
    RX_ALL,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_PduType {
    pub swPduHandle: PduIdType,
    pub length: u8,
    pub id: Can_IdType,
    pub sdu: [u8; 8],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_BaudrateConfigType {
    pub baudrate: Can_BaudrateType,
    pub bit_timing: BxCanBitTiming,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_HwFilterType {
    /// Logical CAN identifier. The bxCAN-specific register encoding is applied
    /// by the driver during initialization.
    pub hw_filter_code: u32,
    /// Logical CAN identifier mask. A set bit participates in matching.
    pub hw_filter_mask: u32,
}

/// Physical allocation of one logical receive filter to a bxCAN filter bank.
///
/// The first implementation deliberately supports one 32-bit mask filter per
/// bank. Keeping the scale and mode in generated configuration makes that
/// limitation explicit and leaves room for 16-bit/list allocation later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_BxCanFilterBankConfigType {
    pub controller_ref: u8,
    pub filter_bank: u8,
    pub filter_match_index: u8,
    pub hrh: Can_HwHandleType,
    pub filter_mode: BxCanFilterMode,
    pub filter_scale: BxCanFilterScale,
    pub fifo: BxCanFilterFifo,
    pub filter: Can_HwFilterType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_BxCanConfigType {
    pub first_can2_filter_bank: u8,
    pub filter_banks: &'static [Can_BxCanFilterBankConfigType],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_ControllerConfigType {
    pub can_controller_number: BxCanControllerNumberType,
    pub baudrate: Can_BaudrateConfigType,
    pub tx_mailboxes_size: u8,
    pub rx_fifo_size: u8,
    pub tx_processing_type: Can_TxProcessingType,
    pub rx_processing_type: Can_RxProcessingType,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_HardwareObjectConfigType {
    pub object_id: Can_HwHandleType,
    pub controller_ref: Can_HwHandleType,
    pub object_type: Can_ObjectType,
    pub handle_type: Can_HandleType,
    pub id_type: Can_IdTypeType,
    pub rx_buffer_type: Can_RxBufferType,
    pub tx_buffer_type: Can_TxBufferType,
    pub hw_object_count: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_ConfigType {
    pub controllers: &'static [Can_ControllerConfigType],
    pub hardware_objects: &'static [Can_HardwareObjectConfigType],
    pub bxcan: Can_BxCanConfigType,
    pub general: Can_GeneralConfigType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_GeneralConfigType {
    pub dev_error_detect: bool,
    pub version_info_api: bool,
    pub multiplexed_transmission: bool,
    pub main_function_rw_period_ms: u32,
    pub main_function_busoff_period_ms: u32,
    pub main_function_mode_period_ms: u32,
    pub main_function_wakeup_period_ms: u32,
}

/* Runtime state configuration */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_ControllerRuntimeStatusType {
    pub controller_state: Can_ControllerStateType,
    pub error_state: Can_ErrorStateType,
    pub hth_status_ref: u8,
    pub hrh_status_ref: u8,
    pub busoff_status: Can_ReturnType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_TxHwObjectStatusType {
    pub mailbox_index: u8,
    pub hth: Can_HwHandleType,
    pub sw_pdu_handle: PduIdType,
    pub is_busy: bool,
    pub transmission_status: Can_ReturnType,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_RxHwObjectStatusType {
    pub curr_rx_fifo: u8,
    pub is_busy: bool,
    pub reception_status: Can_ReturnType,
}
