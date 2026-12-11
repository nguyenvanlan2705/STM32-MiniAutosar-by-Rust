#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::bsw::common_type::{PduIdType, PduInfoType};
#[cfg(feature = "stm32f407")]
use crate::mcal::can::can_type::{Can_ControllerStateType, Can_HwHandleType, Can_IdType};
#[cfg(not(feature = "stm32f407"))]
use crate::mcal::can_external::can_type::{Can_ControllerStateType, Can_HwHandleType, Can_IdType};

pub type CanIf_TxPduIdType = PduIdType;
pub type CanIf_RxPduIdType = PduIdType;
pub type CanIf_ControllerIdType = u8;
pub type CanIf_HrhType = Can_HwHandleType;
pub type CanIf_HthType = Can_HwHandleType;
pub type CanIf_DynamicIdType = Can_IdType;
pub type CanIf_TxQueueSizeType = u16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanIf_ReturnType {
    CANIF_OK,
    CANIF_NOT_OK,
    CANIF_BUSY,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanIf_InitStatusType {
    CANIF_UNINIT,
    CANIF_INIT,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanIf_PduModeType {
    CANIF_OFFLINE,
    CANIF_TX_OFFLINE,
    CANIF_TX_OFFLINE_ACTIVE,
    CANIF_ONLINE,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanIf_NotifStatusType {
    CANIF_NO_NOTIFICATION,
    CANIF_TX_RX_NOTIFICATION,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanIf_UpperLayerType {
    PDUR,
    CANTP,
    CANNM,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanIf_CanIdType {
    STANDARD,
    EXTENDED,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanIf_SoftwareFilterType {
    LINEAR,
    BINARY,
}

/// Maps a public CanIf controller to the controller index understood by MCAL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanIf_ControllerConfigType {
    pub canif_controller_id: CanIf_ControllerIdType,
    pub can_controller_id: u8,
}

/// Static receive L-PDU configuration
///
/// Multiple Rx L-PDUs may reference the same HRH. CanIf first selects the HRH
/// reported by MCAL and then applies the configured CAN ID/mask in software.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanIf_RxPduConfigType {
    pub rx_pdu_id: CanIf_RxPduIdType,
    pub target_pdu_id: PduIdType,
    pub controller_ref: CanIf_ControllerIdType,
    pub hrh_ref: CanIf_HrhType,
    pub can_id: Can_IdType,
    pub can_id_mask: Can_IdType,
    pub can_id_type: CanIf_CanIdType,
    pub expected_dlc: u8,
    pub dlc_check: bool,
    pub upper_layer: CanIf_UpperLayerType,
}

/// Static transmit L-PDU configuration used to build `Can_PduType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanIf_TxPduConfigType {
    pub tx_pdu_id: CanIf_TxPduIdType,
    pub confirmation_pdu_id: PduIdType,
    pub controller_ref: CanIf_ControllerIdType,
    pub hth_ref: CanIf_HthType,
    pub can_id: Can_IdType,
    pub can_id_type: CanIf_CanIdType,
    pub dlc: u8,
    pub upper_layer: CanIf_UpperLayerType,
    pub trigger_transmit: bool,
    pub truncate: bool,
    pub dynamic_can_id: bool,
}

pub type CanIf_RxIndicationCallbackType = fn(PduIdType, &PduInfoType);
pub type CanIf_TxConfirmationCallbackType = fn(PduIdType);
pub type CanIf_TriggerTransmitCallbackType = fn(PduIdType, &mut PduInfoType) -> CanIf_ReturnType;
pub type CanIf_ControllerBusOffCallbackType = fn(CanIf_ControllerIdType);
pub type CanIf_ControllerModeIndicationCallbackType =
    fn(CanIf_ControllerIdType, Can_ControllerStateType);

#[derive(Debug, Clone, Copy)]
pub struct CanIf_UpperLayerConfigType {
    pub upper_layer: CanIf_UpperLayerType,
    pub rx_indication: Option<CanIf_RxIndicationCallbackType>,
    pub tx_confirmation: Option<CanIf_TxConfirmationCallbackType>,
    pub trigger_transmit: Option<CanIf_TriggerTransmitCallbackType>,
}

#[derive(Debug, Clone, Copy)]
pub struct CanIf_ControllerCallbacksType {
    pub bus_off: Option<CanIf_ControllerBusOffCallbackType>,
    pub mode_indication: Option<CanIf_ControllerModeIndicationCallbackType>,
}

#[derive(Debug, Clone, Copy)]
pub struct CanIf_ConfigType {
    pub controllers: &'static [CanIf_ControllerConfigType],
    pub rx_pdus: &'static [CanIf_RxPduConfigType],
    pub tx_pdus: &'static [CanIf_TxPduConfigType],
    pub upper_layers: &'static [CanIf_UpperLayerConfigType],
    pub controller_callbacks: CanIf_ControllerCallbacksType,
    pub software_filter_type: CanIf_SoftwareFilterType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanIf_ControllerRuntimeType {
    pub controller_mode: Can_ControllerStateType,
    pub pdu_mode: CanIf_PduModeType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanIf_RxPduRuntimeType {
    pub notification_status: CanIf_NotifStatusType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanIf_TxPduRuntimeType {
    pub dynamic_can_id: CanIf_DynamicIdType,
    pub notification_status: CanIf_NotifStatusType,
}
