#![allow(dead_code)]
#![allow(non_snake_case)]
use crate::mcal::can::can::*;
use crate::mcal::can::can_type::*;
use crate::mcal::cfg::can_cfg::*;
use crate::register::bxcan::*;
use crate::register::bxcan_type::*;

fn Can_GetTxMailboxIndex(
    tx_hw_object: &Can_HardwareObjectConfigType,
) -> Option<BxCanTxMailboxIndex> {
    let controller = Can_HwHandleTypeToBxCanControllerNumberType(tx_hw_object.controller_ref)?;
    let controller_index = tx_hw_object.controller_ref as usize;
    let config = match Can_GetConfig() {
        Some(config) => config,
        None => return None,
    };
    if controller_index >= CAN_NB_CONTROLLERS {
        return None;
    }
    let controller_runtime = unsafe { CAN_CONTROLER_RUNTIME_STATUS[controller_index] };
    let mut mailbox_index: usize = 0;
    while mailbox_index < config.controllers[controller_index].tx_mailboxes_size as usize
        && mailbox_index < 3
    {
        let tx_status_index = controller_runtime.hth_status_ref as usize + mailbox_index;
        if tx_status_index >= CAN_NB_TX_HW_OBJECTS {
            return None;
        }
        let mailbox = match mailbox_index {
            0 => BxCanTxMailboxIndex::MAILBOX_0,
            1 => BxCanTxMailboxIndex::MAILBOX_1,
            2 => BxCanTxMailboxIndex::MAILBOX_2,
            _ => return None,
        };
        let mailbox_busy = unsafe { CAN_TX_HW_OBJECTS[tx_status_index].is_busy };
        if !mailbox_busy && !bxCan_is_transmit_requested(controller, mailbox) {
            return Some(mailbox);
        }
        mailbox_index += 1;
    }
    None
}
pub fn Can_Write(hoh: Can_HwHandleType, pdu_info: *const Can_PduType) -> Can_ReturnType {
    if !Can_GetDriverInitializationStatus() {
        return Can_ReturnType::CAN_NOT_OK;
    }
    if pdu_info.is_null() {
        return Can_ReturnType::CAN_NOT_OK;
    }
    let config = match Can_GetConfig() {
        Some(config) => config,
        None => return Can_ReturnType::CAN_NOT_OK,
    };
    let pdu_info_ptr = unsafe { &*pdu_info };
    if let Some(hoh_cfg) = Can_GetHardwareObject(config, hoh) {
        if hoh_cfg.controller_ref as usize >= config.controllers.len()
            || hoh_cfg.controller_ref as usize >= CAN_NB_CONTROLLERS
        {
            return Can_ReturnType::CAN_NOT_OK;
        }
        let controller_state = Can_GetControllerState(hoh_cfg.controller_ref as usize);
        if controller_state != Can_ControllerStateType::CAN_CS_STARTED {
            return Can_ReturnType::CAN_NOT_OK;
        }
        if hoh_cfg.object_type != Can_ObjectType::TRANSMIT {
            return Can_ReturnType::CAN_NOT_OK;
        }
        if hoh_cfg.id_type == Can_IdTypeType::MIXED {
            return Can_ReturnType::CAN_NOT_OK;
        }
        if let Some(tx_mailbox_index) = Can_GetTxMailboxIndex(hoh_cfg) {
            let controller_runtime =
                unsafe { CAN_CONTROLER_RUNTIME_STATUS[hoh_cfg.controller_ref as usize] };
            let tx_status_index =
                controller_runtime.hth_status_ref as usize + tx_mailbox_index as usize;
            if tx_mailbox_index as u8
                >= config.controllers[hoh_cfg.controller_ref as usize].tx_mailboxes_size
                || tx_status_index >= CAN_NB_TX_HW_OBJECTS
            {
                return Can_ReturnType::CAN_NOT_OK;
            }
            unsafe {
                CAN_TX_HW_OBJECTS[tx_status_index].mailbox_index = tx_mailbox_index as u8;
                CAN_TX_HW_OBJECTS[tx_status_index].hth = hoh;
                CAN_TX_HW_OBJECTS[tx_status_index].sw_pdu_handle = pdu_info_ptr.swPduHandle;
                CAN_TX_HW_OBJECTS[tx_status_index].is_busy = true;
                CAN_TX_HW_OBJECTS[tx_status_index].transmission_status = Can_ReturnType::CAN_NOT_OK;
            }
            let controller = Can_HwHandleTypeToBxCanControllerNumberType(hoh_cfg.controller_ref);
            if let Some(controller) = controller {
                let is_extended_id = hoh_cfg.id_type == Can_IdTypeType::EXTENDED;
                bxCan_clear_transmit_status(controller, tx_mailbox_index);
                /* Write Header */
                let transmit_status = bxCan_write_header(
                    controller,
                    tx_mailbox_index,
                    pdu_info_ptr.id,
                    is_extended_id,
                    false,
                )
                &&
                /* Write DLC */
                bxCan_write_data_length_code(controller, tx_mailbox_index, pdu_info_ptr.length)
                &&
                /* Write Data */
                bxCan_write_data(controller, tx_mailbox_index, &pdu_info_ptr.sdu);
                if transmit_status {
                    bxCan_request_transmission(controller, tx_mailbox_index);
                    unsafe {
                        CAN_TX_HW_OBJECTS[tx_status_index].is_busy = true;
                        CAN_TX_HW_OBJECTS[tx_status_index].transmission_status =
                            Can_ReturnType::CAN_NOT_OK;
                    }
                    return Can_ReturnType::CAN_OK;
                } else {
                    unsafe {
                        CAN_TX_HW_OBJECTS[tx_status_index].is_busy = false;
                        CAN_TX_HW_OBJECTS[tx_status_index].transmission_status =
                            Can_ReturnType::CAN_NOT_OK;
                    }
                    return Can_ReturnType::CAN_NOT_OK;
                }
            }
            unsafe {
                CAN_TX_HW_OBJECTS[tx_status_index].is_busy = false;
            }
            return Can_ReturnType::CAN_NOT_OK;
        }
        return Can_ReturnType::CAN_BUSY;
    }
    Can_ReturnType::CAN_NOT_OK
}
pub fn Can_MainFunction_Write() {
    if !Can_GetDriverInitializationStatus() {
        return;
    }
    let config = match Can_GetConfig() {
        Some(config) => config,
        None => return,
    };
    let mut controller_index: usize = 0;
    while controller_index < config.controllers.len() {
        let controller_config = &config.controllers[controller_index];
        if controller_config.tx_processing_type == Can_TxProcessingType::CAN_TX_PROCESSING_POLLING
            && Can_GetControllerState(controller_index) == Can_ControllerStateType::CAN_CS_STARTED
        {
            let controller = controller_config.can_controller_number;
            let controller_runtime = unsafe { CAN_CONTROLER_RUNTIME_STATUS[controller_index] };
            let mut mailbox_index: usize = 0;
            while mailbox_index < controller_config.tx_mailboxes_size as usize {
                let mailbox = match Can_ConvertToMailboxIndex(mailbox_index) {
                    Some(mailbox) => mailbox,
                    None => break,
                };
                let tx_status_index = controller_runtime.hth_status_ref as usize + mailbox_index;
                if tx_status_index >= CAN_NB_TX_HW_OBJECTS {
                    break;
                }
                if unsafe { CAN_TX_HW_OBJECTS[tx_status_index].is_busy } {
                    match bxCan_get_transmit_status(controller, mailbox) {
                        BxCanTransmitStatus::PENDING => {}
                        BxCanTransmitStatus::SUCCESS => {
                            bxCan_clear_transmit_status(controller, mailbox);
                            unsafe {
                                CAN_TX_HW_OBJECTS[tx_status_index].is_busy = false;
                                CAN_TX_HW_OBJECTS[tx_status_index].transmission_status =
                                    Can_ReturnType::CAN_OK;
                            }
                            // Connect CanIf_TxConfirmation(swPduHandle) when
                            // the CanIf module is implemented.
                        }
                        BxCanTransmitStatus::ARBITRATION_LOST
                        | BxCanTransmitStatus::TRANSMIT_ERROR => {
                            bxCan_clear_transmit_status(controller, mailbox);
                            unsafe {
                                CAN_TX_HW_OBJECTS[tx_status_index].is_busy = false;
                                CAN_TX_HW_OBJECTS[tx_status_index].transmission_status =
                                    Can_ReturnType::CAN_NOT_OK;
                            }
                        }
                    }
                }
                mailbox_index += 1;
            }
        }
        controller_index += 1;
    }
}
