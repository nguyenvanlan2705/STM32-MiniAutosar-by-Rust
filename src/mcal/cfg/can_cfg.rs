#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::mcal::can::can_type::*;
use crate::register::bxcan_type::{
    BxCanBitTiming, BxCanControllerNumberType, BxCanFilterFifo, BxCanFilterMode, BxCanFilterScale,
};
use core::sync::atomic::AtomicBool;

pub const CAN_NB_CONTROLLERS: usize = 2;

pub const CAN_TIMEOUT: u32 = 100_000;
pub const CAN_CONTROLLERS: &[Can_ControllerConfigType] = &[
    Can_ControllerConfigType {
        can_controller_number: BxCanControllerNumberType::BxCan1,
        baudrate: Can_BaudrateConfigType {
            baudrate: Can_BaudrateType::CAN_500KBPS,
            bit_timing: BxCanBitTiming {
                prescaler: 2,
                time_segment_1: 13,
                time_segment_2: 2,
                sync_jump_width: 1,
            },
        },
        tx_mailboxes_size: CAN_NB_TX_HW_OBJECTS as u8,
        rx_fifo_size: CAN_NB_RX_HW_OBJECTS as u8,
        tx_processing_type: Can_TxProcessingType::CAN_TX_PROCESSING_POLLING,
        rx_processing_type: Can_RxProcessingType::CAN_RX_PROCESSING_POLLING,
    },
    Can_ControllerConfigType {
        can_controller_number: BxCanControllerNumberType::BxCan2,
        baudrate: Can_BaudrateConfigType {
            baudrate: Can_BaudrateType::CAN_500KBPS,
            bit_timing: BxCanBitTiming {
                prescaler: 2,
                time_segment_1: 13,
                time_segment_2: 2,
                sync_jump_width: 1,
            },
        },
        tx_mailboxes_size: 0,
        rx_fifo_size: 0,
        tx_processing_type: Can_TxProcessingType::CAN_TX_PROCESSING_POLLING,
        rx_processing_type: Can_RxProcessingType::CAN_RX_PROCESSING_POLLING,
    },
];

pub const CAN_HARDWARE_OBJECTS: &[Can_HardwareObjectConfigType] = &[
    Can_HardwareObjectConfigType {
        object_id: 0,
        controller_ref: 0,
        object_type: Can_ObjectType::RECEIVE,
        handle_type: Can_HandleType::BASIC,
        id_type: Can_IdTypeType::STANDARD,
        tx_buffer_type: Can_TxBufferType::BUFFER,
        rx_buffer_type: Can_RxBufferType::FIFO0,
        hw_object_count: 1,
    },
    Can_HardwareObjectConfigType {
        object_id: 1,
        controller_ref: 0,
        object_type: Can_ObjectType::TRANSMIT,
        handle_type: Can_HandleType::BASIC,
        id_type: Can_IdTypeType::STANDARD,
        tx_buffer_type: Can_TxBufferType::BUFFER,
        rx_buffer_type: Can_RxBufferType::FIFO0,
        hw_object_count: 3,
    },
];

/// Generated bxCAN allocation for the RECEIVE hardware objects above.
/// Bank 0 accepts every standard data frame and routes it to FIFO0/HRH 0.
pub const CAN_BXCAN_FILTER_BANKS: &[Can_BxCanFilterBankConfigType] =
    &[Can_BxCanFilterBankConfigType {
        controller_ref: 0,
        filter_bank: 0,
        filter_match_index: 0,
        hrh: 0,
        filter_mode: BxCanFilterMode::MASK,
        filter_scale: BxCanFilterScale::SCALE_32_BIT,
        fifo: BxCanFilterFifo::FIFO0,
        filter: Can_HwFilterType {
            hw_filter_code: 0,
            hw_filter_mask: 0,
        },
    }];

pub const CAN_BXCAN: Can_BxCanConfigType = Can_BxCanConfigType {
    first_can2_filter_bank: 14,
    filter_banks: CAN_BXCAN_FILTER_BANKS,
};

pub const CAN_GENERAL: Can_GeneralConfigType = Can_GeneralConfigType {
    dev_error_detect: false,
    version_info_api: false,
    multiplexed_transmission: false,
    main_function_rw_period_ms: 10,
    main_function_busoff_period_ms: 0,
    main_function_mode_period_ms: 0,
    main_function_wakeup_period_ms: 0,
};

pub const CAN_CONFIG: Can_ConfigType = Can_ConfigType {
    controllers: CAN_CONTROLLERS,
    hardware_objects: CAN_HARDWARE_OBJECTS,
    bxcan: CAN_BXCAN,
    general: CAN_GENERAL,
};
/* Runtime configuration */
pub const CAN_NB_TX_HW_OBJECTS: usize = 3;
pub const CAN_NB_RX_HW_OBJECTS: usize = 2;

pub static mut CAN_TX_HW_OBJECTS: [Can_TxHwObjectStatusType; CAN_NB_TX_HW_OBJECTS] = [
    Can_TxHwObjectStatusType {
        mailbox_index: 0,
        hth: 0,
        sw_pdu_handle: 0,
        is_busy: false,
        transmission_status: Can_ReturnType::CAN_NOT_OK,
    },
    Can_TxHwObjectStatusType {
        mailbox_index: 1,
        hth: 0,
        sw_pdu_handle: 0,
        is_busy: false,
        transmission_status: Can_ReturnType::CAN_NOT_OK,
    },
    Can_TxHwObjectStatusType {
        mailbox_index: 2,
        hth: 0,
        sw_pdu_handle: 0,
        is_busy: false,
        transmission_status: Can_ReturnType::CAN_NOT_OK,
    },
];
pub static mut CAN_RX_HW_OBJECTS: [Can_RxHwObjectStatusType; CAN_NB_RX_HW_OBJECTS] = [
    Can_RxHwObjectStatusType {
        curr_rx_fifo: 0,
        is_busy: false,
        reception_status: Can_ReturnType::CAN_NOT_OK,
    },
    Can_RxHwObjectStatusType {
        curr_rx_fifo: 1,
        is_busy: false,
        reception_status: Can_ReturnType::CAN_NOT_OK,
    },
];

pub static mut CAN_CONTROLER_RUNTIME_STATUS: [Can_ControllerRuntimeStatusType; CAN_NB_CONTROLLERS] = [
    Can_ControllerRuntimeStatusType {
        controller_state: Can_ControllerStateType::CAN_CS_UNINIT,
        error_state: Can_ErrorStateType::CAN_ERRORSTATE_ACTIVE,
        hth_status_ref: 0,
        hrh_status_ref: 0,
        busoff_status: Can_ReturnType::CAN_NOT_OK,
    },
    Can_ControllerRuntimeStatusType {
        controller_state: Can_ControllerStateType::CAN_CS_UNINIT,
        error_state: Can_ErrorStateType::CAN_ERRORSTATE_ACTIVE,
        // CAN2 has no configured HTH/HRH yet. One-past-end references are safe
        // because both allocated slot counts are zero.
        hth_status_ref: CAN_NB_TX_HW_OBJECTS as u8,
        hrh_status_ref: CAN_NB_RX_HW_OBJECTS as u8,
        busoff_status: Can_ReturnType::CAN_NOT_OK,
    },
];

pub static mut CAN_CONFIG_PTR: Option<&'static Can_ConfigType> = None;
pub static CAN_DRIVER_INITIALIZED: AtomicBool = AtomicBool::new(false); // This will be set to true in Can_Init function
