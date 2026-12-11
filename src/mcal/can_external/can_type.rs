#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::bsw::common_type::PduIdType;
use crate::mcal::external::mcp2515_type::{MCP2515BaudRate, Mcp2515DeviceId};

pub type Can_IdType = u32; // CAN Identifier type, can be 11-bit or 29-bit depending on the configuration

pub type Can_HwHandleType = u8; // Hardware handle type, can be used to identify hardware resources

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_ReturnType {
    CAN_OK,
    CAN_NOT_OK,
    CAN_BUSY,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Can_StateTransitionType {
    CAN_T_START,
    CAN_T_STOP,
    CAN_T_SLEEP,
    CAN_T_WAKEUP,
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
pub enum Can_IdTypeConfig {
    STANDARD,
    EXTENDED,
    MIXED,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mcp2515BufferType {
    TXB0,
    TXB1,
    TXB2,
    RXB0,
    RXB1,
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
pub struct Can_PduType {
    pub swPduHandle: PduIdType,
    pub length: u8,
    pub id: Can_IdType,
    pub sdu: *const u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_HwType {
    pub CanId: Can_IdType,
    pub Hoh: Can_HwHandleType,
    pub ControllerId: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_ControllerConfigType {
    pub controller_id: u8,
    pub mcp2515_device_id: Mcp2515DeviceId,
    pub baudrate: MCP2515BaudRate,
}
pub struct Can_ControllerConfigSetType {
    pub controllers: &'static [Can_ControllerConfigType],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_HardwareObjectConfigType {
    pub object_id: Can_HwHandleType,
    pub controller_ref: u8,
    pub object_type: Can_ObjectType,
    pub handle_type: Can_HandleType,
    pub id_type: Can_IdTypeConfig,
    pub object_count: u8,
    pub id_filter: Can_IdType,
    pub hw_filter_mask: Can_IdType,
    pub mcp2515_buffer: Mcp2515BufferType,
}
pub struct Can_HardwareObjectConfigSetType {
    pub hardware_objects: &'static [Can_HardwareObjectConfigType],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_ConfigType {
    pub controllers: &'static [Can_ControllerConfigType],
    pub hardware_objects: &'static [Can_HardwareObjectConfigType],
    pub general: Can_GeneralConfigType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Can_GeneralConfigType {
    pub dev_error_detect: bool,
    pub version_info_api: bool,
    pub multiplexed_transmission: bool,
    pub main_function_write_period_ms: u32,
    pub main_function_read_period_ms: u32,
    pub main_function_busoff_period_ms: u32,
    pub main_function_mode_period_ms: u32,
}
