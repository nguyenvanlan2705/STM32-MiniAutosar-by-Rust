#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::bsw::canif::canif_type::{
    CanIf_CanIdType, CanIf_ControllerConfigType, CanIf_RxPduConfigType, CanIf_TxPduConfigType,
    CanIf_UpperLayerType,
};

pub const CANIF_RXLPDUS_CONFIG: &[CanIf_RxPduConfigType] = &[
    CanIf_RxPduConfigType {
        rx_pdu_id: 0,
        target_pdu_id: 0,
        controller_ref: 0,
        hrh_ref: 0,
        can_id: 0x550,
        can_id_mask: 0xffff,
        can_id_type: CanIf_CanIdType::STANDARD,
        dlc_check: true,
        expected_dlc: 8,
        upper_layer: CanIf_UpperLayerType::PDUR,
    },
    CanIf_RxPduConfigType {
        rx_pdu_id: 1,
        target_pdu_id: 1,
        controller_ref: 0,
        hrh_ref: 1,
        can_id: 0x0aa,
        can_id_mask: 0xffff,
        can_id_type: CanIf_CanIdType::STANDARD,
        dlc_check: true,
        expected_dlc: 8,
        upper_layer: CanIf_UpperLayerType::PDUR,
    },
];

pub const CANIF_TXLPDUS_CONFIG: &[CanIf_TxPduConfigType] = &[
    CanIf_TxPduConfigType {
        tx_pdu_id: 0,
        confirmation_pdu_id: 0,
        controller_ref: 0,
        can_id: 0x123,
        can_id_type: CanIf_CanIdType::STANDARD,
        dlc: 8,
        dynamic_can_id: false,
        hth_ref: 0,
        trigger_transmit: false,
        truncate: true,
        upper_layer: CanIf_UpperLayerType::PDUR,
    },
    CanIf_TxPduConfigType {
        tx_pdu_id: 1,
        confirmation_pdu_id: 1,
        controller_ref: 1,
        can_id: 0x345,
        can_id_type: CanIf_CanIdType::STANDARD,
        dlc: 5,
        dynamic_can_id: false,
        hth_ref: 0,
        trigger_transmit: true,
        truncate: false,
        upper_layer: CanIf_UpperLayerType::PDUR,
    },
];

pub const CANIF_CANCONTROLLER_CONFIG: &[CanIf_ControllerConfigType] =
    &[CanIf_ControllerConfigType {
        canif_controller_id: 0,
        can_controller_id: 0, //CAN1
    }];

pub const CANIF_CONFIG: &[CanIf_ConfigType] = 
    &[
        
    ]