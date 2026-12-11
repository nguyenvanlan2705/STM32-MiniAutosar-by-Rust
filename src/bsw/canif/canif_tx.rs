#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::bsw::canif::canif_type::*;
use crate::bsw::cfg::canif_cfg::*;
use crate::bsw::common_type::*;
use crate::mcal::can::can_type::*;

fn CanIf_GetPduFromId(TxPduId: PduIdType) -> Option<CanIf_TxPduConfigType> {
    let config = unsafe { CANIF_CFG_PTR }?;
    for pdu in config.tx_pdus {
        if TxPduId == pdu.tx_pdu_id {
            return Some(*pdu);
        }
    }
    None
}
fn CanIf_DetCheckTransmit(TxPduId: PduIdType, PduInfo: *const PduInfoType) -> CanIf_ReturnType {
    if PduInfo.is_null() {
        /* DET error report */
        return CanIf_ReturnType::CANIF_NOT_OK;
    }
    unsafe {
        let pdu_info = Some(&*PduInfo);
        if let Some(pdu_info_ptr) = pdu_info {
            if pdu_info_ptr.length > CANIF_DLC_MAX_LENGTH as u32 {
                /* DET error report */
                return CanIf_ReturnType::CANIF_NOT_OK;
            }
            if pdu_info_ptr.data.is_null() {
                /* DET error report */
                return CanIf_ReturnType::CANIF_NOT_OK;
            }
        }
    }

    if TxPduId > CANIF_NUMBER_OF_TX_PDUS as u16 {
        /* DET error report */
        return CanIf_ReturnType::CANIF_NOT_OK;
    }
    return CanIf_ReturnType::CANIF_OK;
}
pub fn CanIf_Transmit(TxPduId: PduIdType, PduInfo: *const PduInfoType) -> CanIf_ReturnType {}
