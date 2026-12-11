#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
use crate::bsw::canif::canif_type::{
    CanIf_CanIdType, CanIf_ConfigType, CanIf_ControllerCallbacksType, CanIf_ControllerConfigType,
    CanIf_ControllerRuntimeType, CanIf_InitStatusType, CanIf_LPduType, CanIf_NotifStatusType,
    CanIf_PduModeType, CanIf_RxPduConfigType, CanIf_RxPduRuntimeType, CanIf_SoftwareFilterType,
    CanIf_TxPduConfigType, CanIf_TxPduRuntimeType,
};
#[cfg(feature = "stm32f407")]
use crate::mcal::can::can_type::Can_ControllerStateType;
#[cfg(not(feature = "stm32f407"))]
use crate::mcal::can_external::can_type::Can_ControllerStateType;

// Native bxCAN CAN1 mapping from the MCAL CAN configuration.
const CANIF_CAN1_CONTROLLER_ID: u8 = 0;
const CAN1_MCAL_CONTROLLER_ID: u8 = 0;
const CAN1_HRH: u8 = 0;
const CAN1_HTH: u8 = 1;
const STANDARD_CAN_ID_MASK: u32 = 0x7FF;
pub const CANIF_NUMBER_OF_CONTROLLER: usize = 1;
pub const CANIF_NUMBER_OF_TX_PDUS: usize = 2;
pub const CANIF_NUMBER_OF_RX_PDUS: usize = 2;
pub const CANIF_DLC_MAX_LENGTH: u8 = 8;
// The hardware filter accepts all standard data frames on HRH 0.
// Both Rx PDUs share that HRH and require CAN ID matching in CanIf.
pub const CANIF_RXLPDUS_CONFIG: &[CanIf_RxPduConfigType] = &[
    CanIf_RxPduConfigType {
        rx_pdu_id: 0,
        target_pdu_id: 0,
        controller_ref: CANIF_CAN1_CONTROLLER_ID,
        lpdu_type: CanIf_LPduType::CANIF_FULL_CAN,
        hrh_ref: CAN1_HRH,
        can_id: 0x055,
        can_id_mask: STANDARD_CAN_ID_MASK,
        can_id_type: CanIf_CanIdType::STANDARD,
        dlc_check: true,
        expected_dlc: 8,
        rx_indication: None,
    },
    CanIf_RxPduConfigType {
        rx_pdu_id: 1,
        target_pdu_id: 1,
        controller_ref: CANIF_CAN1_CONTROLLER_ID,
        lpdu_type: CanIf_LPduType::CANIF_FULL_CAN,
        hrh_ref: CAN1_HRH,
        can_id: 0x0aa,
        can_id_mask: STANDARD_CAN_ID_MASK,
        can_id_type: CanIf_CanIdType::STANDARD,
        dlc_check: true,
        expected_dlc: 8,
        rx_indication: None,
    },
];

pub const CANIF_TXLPDUS_CONFIG: &[CanIf_TxPduConfigType] = &[
    CanIf_TxPduConfigType {
        tx_pdu_id: 0,
        confirmation_pdu_id: 0,
        controller_ref: CANIF_CAN1_CONTROLLER_ID,
        lpdu_type: CanIf_LPduType::CANIF_FULL_CAN,
        can_id: 0x123,
        can_id_type: CanIf_CanIdType::STANDARD,
        dlc: 8,
        dynamic_can_id: false,
        hth_ref: CAN1_HTH,
        trigger_transmit: None,
        truncate: true,
        tx_confirmation: None,
    },
    CanIf_TxPduConfigType {
        tx_pdu_id: 1,
        confirmation_pdu_id: 1,
        controller_ref: CANIF_CAN1_CONTROLLER_ID,
        lpdu_type: CanIf_LPduType::CANIF_FULL_CAN,
        can_id: 0x345,
        can_id_type: CanIf_CanIdType::STANDARD,
        dlc: 5,
        dynamic_can_id: false,
        hth_ref: CAN1_HTH,
        trigger_transmit: None,
        truncate: false,
        tx_confirmation: None,
    },
];

pub const CANIF_CANCONTROLLER_CONFIG: &[CanIf_ControllerConfigType] =
    &[CanIf_ControllerConfigType {
        canif_controller_id: CANIF_CAN1_CONTROLLER_ID,
        can_controller_id: CAN1_MCAL_CONTROLLER_ID,
    }];

pub const CANIF_CONFIG: CanIf_ConfigType = CanIf_ConfigType {
    controllers: CANIF_CANCONTROLLER_CONFIG,
    tx_pdus: CANIF_TXLPDUS_CONFIG,
    rx_pdus: CANIF_RXLPDUS_CONFIG,
    number_of_controllers: CANIF_NUMBER_OF_CONTROLLER,
    number_of_rx_pdus: CANIF_NUMBER_OF_RX_PDUS,
    number_of_tx_pdus: CANIF_NUMBER_OF_TX_PDUS,
    controller_callbacks: CanIf_ControllerCallbacksType {
        bus_off: None,
        mode_indication: None,
    },
    software_filter_type: CanIf_SoftwareFilterType::LINEAR,
};

/* RUNTIME CONFIG */
pub static mut CANIF_INITIALIZED: CanIf_InitStatusType = CanIf_InitStatusType::CANIF_UNINIT;
pub static mut CANIF_CONTROLLER_STATUS: [CanIf_ControllerRuntimeType; CANIF_NUMBER_OF_CONTROLLER] =
    [CanIf_ControllerRuntimeType {
        controller_mode: Can_ControllerStateType::CAN_CS_STOPPED,
        pdu_mode: CanIf_PduModeType::CANIF_OFFLINE,
    }];

pub static mut CANIF_RXPDU_STATUS: [CanIf_RxPduRuntimeType; CANIF_NUMBER_OF_RX_PDUS] = [
    CanIf_RxPduRuntimeType {
        notification_status: CanIf_NotifStatusType::CANIF_NO_NOTIFICATION,
    },
    CanIf_RxPduRuntimeType {
        notification_status: CanIf_NotifStatusType::CANIF_NO_NOTIFICATION,
    },
];

pub static mut CANIF_TXPDU_STATUS: [CanIf_TxPduRuntimeType; CANIF_NUMBER_OF_TX_PDUS] = [
    CanIf_TxPduRuntimeType {
        dynamic_can_id: None,
        notification_status: CanIf_NotifStatusType::CANIF_NO_NOTIFICATION,
    },
    CanIf_TxPduRuntimeType {
        dynamic_can_id: None,
        notification_status: CanIf_NotifStatusType::CANIF_NO_NOTIFICATION,
    },
];

pub static mut CANIF_CFG_PTR: Option<&'static CanIf_ConfigType> = None;
