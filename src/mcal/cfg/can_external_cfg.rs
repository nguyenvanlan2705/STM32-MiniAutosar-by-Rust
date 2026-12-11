#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
use crate::mcal::can_external::can_type::{
    Can_ConfigType, Can_ControllerConfigSetType, Can_ControllerConfigType, Can_GeneralConfigType,
    Can_HandleType, Can_HardwareObjectConfigSetType, Can_HardwareObjectConfigType,
    Can_IdTypeConfig, Can_ObjectType, Mcp2515BufferType,
};
use crate::mcal::external::mcp2515_type::{MCP2515BaudRate, Mcp2515DeviceId};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU16};

pub const CAN_CONTROLLER_CONFIG_SET: Can_ControllerConfigSetType = Can_ControllerConfigSetType {
    controllers: &[
        Can_ControllerConfigType {
            controller_id: 0,
            mcp2515_device_id: Mcp2515DeviceId::MCP2515_1,
            baudrate: MCP2515BaudRate::BAUD_500KBPS,
        },
        Can_ControllerConfigType {
            controller_id: 1,
            mcp2515_device_id: Mcp2515DeviceId::MCP2515_2,
            baudrate: MCP2515BaudRate::BAUD_500KBPS,
        },
    ],
};
pub const CAN_HARDWARE_OBJECT_CONFIG_SET: Can_HardwareObjectConfigSetType =
    Can_HardwareObjectConfigSetType {
        hardware_objects: &[
            // Hardware Object 0: Receive object for Controller 0 (MCP2515_1)
            Can_HardwareObjectConfigType {
                object_id: 0, //hth0
                controller_ref: 0,
                object_type: Can_ObjectType::TRANSMIT,
                handle_type: Can_HandleType::BASIC,
                id_type: Can_IdTypeConfig::STANDARD,
                object_count: 1,
                id_filter: 0x100,
                hw_filter_mask: 0x7FF,
                mcp2515_buffer: Mcp2515BufferType::TXB0,
            },
            Can_HardwareObjectConfigType {
                object_id: 1, //hrh0
                controller_ref: 0,
                object_type: Can_ObjectType::RECEIVE,
                handle_type: Can_HandleType::BASIC,
                id_type: Can_IdTypeConfig::STANDARD,
                object_count: 1,
                id_filter: 0x200,
                hw_filter_mask: 0x7FF,
                mcp2515_buffer: Mcp2515BufferType::RXB0,
            },
            Can_HardwareObjectConfigType {
                object_id: 2, //hth1
                controller_ref: 1,
                object_type: Can_ObjectType::TRANSMIT,
                handle_type: Can_HandleType::BASIC,
                id_type: Can_IdTypeConfig::STANDARD,
                object_count: 1,
                id_filter: 0x300,
                hw_filter_mask: 0x7FF,
                mcp2515_buffer: Mcp2515BufferType::TXB0,
            },
            Can_HardwareObjectConfigType {
                object_id: 3, //hrh1
                controller_ref: 1,
                object_type: Can_ObjectType::RECEIVE,
                handle_type: Can_HandleType::BASIC,
                id_type: Can_IdTypeConfig::STANDARD,
                object_count: 1,
                id_filter: 0x400,
                hw_filter_mask: 0x7FF,
                mcp2515_buffer: Mcp2515BufferType::RXB0,
            },
        ],
    };
pub const CAN_GENERAL_CONFIG: Can_GeneralConfigType = Can_GeneralConfigType {
    dev_error_detect: false,
    version_info_api: false,
    multiplexed_transmission: false,
    main_function_write_period_ms: 10,
    main_function_read_period_ms: 10,
    main_function_busoff_period_ms: 100,
    main_function_mode_period_ms: 100,
};

pub const CAN_CONFIG: Can_ConfigType = Can_ConfigType {
    controllers: CAN_CONTROLLER_CONFIG_SET.controllers,
    hardware_objects: CAN_HARDWARE_OBJECT_CONFIG_SET.hardware_objects,
    general: CAN_GENERAL_CONFIG,
};

pub const CAN_HARDWARE_OBJECT_COUNT: usize = CAN_CONFIG.hardware_objects.len();
pub const CAN_INVALID_PDUID: u16 = 0xFFFF;

pub static mut CAN_CONFIG_PTR: Option<&'static Can_ConfigType> = None; // This will be set in Can_Init function
pub static CAN_EXTERNAL_DRIVER_INITIALIZED: AtomicBool = AtomicBool::new(false); // This will be set to true in Can_Init function
pub static CAN_CONTROLLER_STATE: [AtomicU8; 2] = [AtomicU8::new(0), AtomicU8::new(0)]; // Runtime state by configured controller index
pub static CAN_HTH_PENDING: [AtomicBool; CAN_HARDWARE_OBJECT_COUNT] =
    [const { AtomicBool::new(false) }; CAN_HARDWARE_OBJECT_COUNT];
pub static CAN_HTH_ACTIVE_SW_PDU: [AtomicU16; CAN_HARDWARE_OBJECT_COUNT] =
    [const { AtomicU16::new(CAN_INVALID_PDUID) }; CAN_HARDWARE_OBJECT_COUNT];
