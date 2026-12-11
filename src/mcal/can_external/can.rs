#![allow(dead_code)]

use crate::mcal::can_external::can_type::{
    Can_ConfigType, Can_ControllerConfigType, Can_ControllerStateType, Can_GeneralConfigType,
    Can_HardwareObjectConfigType, Can_IdTypeConfig, Can_ObjectType, Can_PduType, Can_ReturnType,
    Can_StateTransitionType, Mcp2515BufferType,
};
use crate::mcal::cfg::can_external_cfg::{
    CAN_CONFIG_PTR, CAN_CONTROLLER_STATE, CAN_EXTERNAL_DRIVER_INITIALIZED, CAN_HTH_ACTIVE_SW_PDU,
    CAN_HTH_PENDING, CAN_INVALID_PDUID,
};
use crate::mcal::external::mcp2515::{
    mcp_2515_request_to_send, mcp2515_abort_tx_buffer, mcp2515_bit_modify, mcp2515_read,
    mcp2515_reset, mcp2515_set_baudrate, mcp2515_set_mode, mcp2515_tx_buffer_is_pending,
    mcp2515_write_data, mcp2515_write_header,
};
use crate::mcal::external::mcp2515_type::{MCP2515Mode, MCP2515Register, MCP2515ReturnType};
use core::sync::atomic::Ordering;

// =========================
// Public API
// =========================
pub fn can_init(config: *const Can_ConfigType) {
    if config.is_null() {
        return;
    }

    unsafe {
        CAN_CONFIG_PTR = Some(&*config);
    }

    if let Some(can_config) = can_get_config() {
        for controller in can_config.controllers.iter() {
            let _ = can_set_controller_state(
                controller.controller_id,
                Can_ControllerStateType::CAN_CS_UNINIT,
            );

            if mcp2515_reset(controller.mcp2515_device_id) != MCP2515ReturnType::MCP2515_E_OK {
                continue;
            }

            mcp2515_set_baudrate(controller.mcp2515_device_id, controller.baudrate);

            if mcp2515_set_mode(controller.mcp2515_device_id, MCP2515Mode::CONFIGURATION)
                != MCP2515ReturnType::MCP2515_E_OK
            {
                continue;
            }

            let _ = can_set_controller_state(
                controller.controller_id,
                Can_ControllerStateType::CAN_CS_STOPPED,
            );
        }
    }
    for index in 0..CAN_HTH_PENDING.len() {
        can_clear_hth_runtime_index(index);
    }
    CAN_EXTERNAL_DRIVER_INITIALIZED.store(true, Ordering::SeqCst);
}

pub fn can_setcontrollermode(
    controller_id: u8,
    transition: Can_StateTransitionType,
) -> Can_ReturnType {
    if !can_is_driver_initialized() {
        return Can_ReturnType::CAN_NOT_OK;
    }

    let controller_config = match can_get_controller_config(controller_id) {
        Some(config) => config,
        None => return Can_ReturnType::CAN_NOT_OK,
    };

    match transition {
        Can_StateTransitionType::CAN_T_START => {
            if mcp2515_set_mode(controller_config.mcp2515_device_id, MCP2515Mode::NORMAL)
                != MCP2515ReturnType::MCP2515_E_OK
            {
                return Can_ReturnType::CAN_NOT_OK;
            }

            can_set_controller_state(controller_id, Can_ControllerStateType::CAN_CS_STARTED)
        }
        Can_StateTransitionType::CAN_T_STOP => {
            if mcp2515_set_mode(
                controller_config.mcp2515_device_id,
                MCP2515Mode::CONFIGURATION,
            ) != MCP2515ReturnType::MCP2515_E_OK
            {
                return Can_ReturnType::CAN_NOT_OK;
            }

            can_set_controller_state(controller_id, Can_ControllerStateType::CAN_CS_STOPPED)
        }
        _ => Can_ReturnType::CAN_NOT_OK,
    }
}

pub fn can_getcontrollermode(controller_id: u8) -> Option<Can_ControllerStateType> {
    let state_index = can_get_controller_state_index(controller_id)?;
    let state_value = CAN_CONTROLLER_STATE[state_index].load(Ordering::SeqCst);

    match state_value {
        0 => Some(Can_ControllerStateType::CAN_CS_UNINIT),
        1 => Some(Can_ControllerStateType::CAN_CS_STARTED),
        2 => Some(Can_ControllerStateType::CAN_CS_STOPPED),
        3 => Some(Can_ControllerStateType::CAN_CS_SLEEP),
        _ => None,
    }
}

pub fn can_write(hth: u8, pdu_info: &Can_PduType) -> Can_ReturnType {
    if !can_is_driver_initialized() {
        return Can_ReturnType::CAN_NOT_OK;
    }

    let hth_config = match can_get_hardware_object_config(hth) {
        Some(config) => config,
        None => return Can_ReturnType::CAN_NOT_OK,
    };
    if !can_is_transmit_object(hth_config) {
        return Can_ReturnType::CAN_NOT_OK;
    }

    if can_is_hth_pending(hth) {
        return Can_ReturnType::CAN_BUSY;
    }

    if can_getcontrollermode(hth_config.controller_ref)
        != Some(Can_ControllerStateType::CAN_CS_STARTED)
    {
        return Can_ReturnType::CAN_NOT_OK;
    }

    let result = can_write_frame(hth_config, pdu_info);
    if result != Can_ReturnType::CAN_OK {
        return result;
    }

    can_set_pending_hth(hth, pdu_info.swPduHandle)
}

pub fn can_cancel_write(hth: u8) -> Can_ReturnType {
    if !can_is_driver_initialized() {
        return Can_ReturnType::CAN_NOT_OK;
    }

    let hth_config = match can_get_hardware_object_config(hth) {
        Some(config) => config,
        None => return Can_ReturnType::CAN_NOT_OK,
    };
    if !can_is_transmit_object(hth_config) {
        return Can_ReturnType::CAN_NOT_OK;
    }

    let controller_config = match can_get_controller_config(hth_config.controller_ref) {
        Some(config) => config,
        None => return Can_ReturnType::CAN_NOT_OK,
    };

    let tx_buffer_number = match can_tx_buffer_number(hth_config.mcp2515_buffer) {
        Some(buffer_number) => buffer_number,
        None => return Can_ReturnType::CAN_NOT_OK,
    };

    let abort_result =
        mcp2515_abort_tx_buffer(controller_config.mcp2515_device_id, tx_buffer_number);

    if let Some(tx_flag) = can_tx_interrupt_flag(hth_config.mcp2515_buffer) {
        let _ = mcp2515_bit_modify(
            controller_config.mcp2515_device_id,
            MCP2515Register::CANINTF as u8,
            tx_flag,
            0x00,
        );
    }

    let _ = can_clear_pending_hth(hth);
    if abort_result == MCP2515ReturnType::MCP2515_E_OK {
        Can_ReturnType::CAN_OK
    } else {
        Can_ReturnType::CAN_NOT_OK
    }
}

// ==============================
// Main Functions for POLLING MODE
// ==============================

const MCP2515_ERRIF: u8 = 0x20;
const MCP2515_MERRF: u8 = 0x80;
const MCP2515_TX_ERROR_MASK: u8 = MCP2515_ERRIF | MCP2515_MERRF;

pub fn can_mainfunction_write() {
    // TODO: poll TX confirmation flags and release pending HTH state.
    if !can_is_driver_initialized() {
        return;
    }
    let can_cfg = match can_get_config() {
        Some(cfg) => cfg,
        None => return,
    };
    for hoh in can_cfg.hardware_objects.iter() {
        if !can_is_transmit_object(hoh) {
            continue;
        }
        let hth_pending_index = match can_get_hth_pending_index(hoh.object_id) {
            Some(index) => index,
            None => continue,
        };
        if CAN_HTH_PENDING[hth_pending_index].load(Ordering::SeqCst) {
            let controller_config = match can_get_controller_config(hoh.controller_ref) {
                Some(config) => config,
                None => continue,
            };
            let tx_buffer_number = match can_tx_buffer_number(hoh.mcp2515_buffer) {
                Some(buffer_number) => buffer_number,
                None => continue,
            };
            let tx_flag = match can_tx_interrupt_flag(hoh.mcp2515_buffer) {
                Some(flag) => flag,
                None => continue,
            };
            let mut canintf = [0u8; 1];
            if mcp2515_read(
                controller_config.mcp2515_device_id,
                MCP2515Register::CANINTF as u8,
                &mut canintf,
            ) != MCP2515ReturnType::MCP2515_E_OK
            {
                continue;
            }

            if canintf[0] & tx_flag != 0 {
                let active_sw_pdu = can_get_active_sw_pdu(hoh.object_id);
                let _ = mcp2515_bit_modify(
                    controller_config.mcp2515_device_id,
                    MCP2515Register::CANINTF as u8,
                    tx_flag,
                    0x00,
                );
                let _ = can_clear_pending_hth(hoh.object_id);
                // call CanIf_TxConfirmation(active_sw_pdu) here if needed
                let _ = active_sw_pdu;
                continue;
            }

            if canintf[0] & MCP2515_TX_ERROR_MASK != 0 {
                continue;
            }

            match mcp2515_tx_buffer_is_pending(
                controller_config.mcp2515_device_id,
                tx_buffer_number,
            ) {
                Some(true) => continue,
                Some(false) => {
                    let _ = can_clear_pending_hth(hoh.object_id);
                }
                None => continue,
            }
        }
    }
}

pub fn can_mainfunction_read() {
    // TODO: poll RX flags and report received frames to upper layer.
}

pub fn can_mainfunction_busoff() {
    // TODO: poll bus-off/error state.
}

pub fn can_mainfunction_mode() {
    // TODO: poll mode transition state if mode changes become asynchronous.
}

// =========================
// Internal Config Access
// =========================
fn can_tx_interrupt_flag(txbuffer: Mcp2515BufferType) -> Option<u8> {
    match txbuffer {
        Mcp2515BufferType::TXB0 => Some(0x04),
        Mcp2515BufferType::TXB1 => Some(0x08),
        Mcp2515BufferType::TXB2 => Some(0x10),
        _ => None,
    }
}
fn can_get_hth_pending_index(hth: u8) -> Option<usize> {
    let can_cfg = can_get_config()?;
    for (index, hoh) in can_cfg.hardware_objects.iter().enumerate() {
        if hoh.object_id == hth
            && can_is_transmit_object(hoh)
            && index < CAN_HTH_PENDING.len()
            && index < CAN_HTH_ACTIVE_SW_PDU.len()
        {
            return Some(index);
        }
    }
    None
}
fn can_get_config() -> Option<&'static Can_ConfigType> {
    unsafe { CAN_CONFIG_PTR }
}

fn can_get_controller_config(controller_id: u8) -> Option<&'static Can_ControllerConfigType> {
    let config = can_get_config()?;

    for controller in config.controllers.iter() {
        if controller.controller_id == controller_id {
            return Some(controller);
        }
    }

    None
}

fn can_get_hardware_object_config(object_id: u8) -> Option<&'static Can_HardwareObjectConfigType> {
    let config = can_get_config()?;

    for hardware_object in config.hardware_objects.iter() {
        if hardware_object.object_id == object_id {
            return Some(hardware_object);
        }
    }

    None
}

fn can_get_controller_state_index(controller_id: u8) -> Option<usize> {
    let config = can_get_config()?;

    for (index, controller) in config.controllers.iter().enumerate() {
        if controller.controller_id == controller_id && index < CAN_CONTROLLER_STATE.len() {
            return Some(index);
        }
    }

    None
}

fn can_get_general_config() -> Option<&'static Can_GeneralConfigType> {
    Some(&can_get_config()?.general)
}

// =========================
// Internal Runtime State Helpers
// =========================

fn can_is_hth_pending(hth: u8) -> bool {
    let hth_pending_index = match can_get_hth_pending_index(hth) {
        Some(index) => index,
        None => return false,
    };

    CAN_HTH_PENDING[hth_pending_index].load(Ordering::SeqCst)
}

fn can_set_pending_hth(hth: u8, sw_pdu: u16) -> Can_ReturnType {
    let hth_pending_index = match can_get_hth_pending_index(hth) {
        Some(index) => index,
        None => return Can_ReturnType::CAN_NOT_OK,
    };

    CAN_HTH_ACTIVE_SW_PDU[hth_pending_index].store(sw_pdu, Ordering::SeqCst);
    CAN_HTH_PENDING[hth_pending_index].store(true, Ordering::SeqCst);
    Can_ReturnType::CAN_OK
}

fn can_clear_pending_hth(hth: u8) -> Can_ReturnType {
    let hth_pending_index = match can_get_hth_pending_index(hth) {
        Some(index) => index,
        None => return Can_ReturnType::CAN_NOT_OK,
    };

    can_clear_hth_runtime_index(hth_pending_index);
    Can_ReturnType::CAN_OK
}

fn can_clear_hth_runtime_index(index: usize) {
    if index < CAN_HTH_PENDING.len() && index < CAN_HTH_ACTIVE_SW_PDU.len() {
        CAN_HTH_PENDING[index].store(false, Ordering::SeqCst);
        CAN_HTH_ACTIVE_SW_PDU[index].store(CAN_INVALID_PDUID, Ordering::SeqCst);
    }
}

fn can_get_active_sw_pdu(hth: u8) -> Option<u16> {
    let hth_pending_index = match can_get_hth_pending_index(hth) {
        Some(index) => index,
        None => return None,
    };

    let active_sw_pdu = CAN_HTH_ACTIVE_SW_PDU[hth_pending_index].load(Ordering::SeqCst);
    if active_sw_pdu == CAN_INVALID_PDUID {
        None
    } else {
        Some(active_sw_pdu)
    }
}
fn can_is_driver_initialized() -> bool {
    CAN_EXTERNAL_DRIVER_INITIALIZED.load(Ordering::SeqCst)
}

fn can_set_controller_state(controller_id: u8, state: Can_ControllerStateType) -> Can_ReturnType {
    let state_index = match can_get_controller_state_index(controller_id) {
        Some(index) => index,
        None => return Can_ReturnType::CAN_NOT_OK,
    };

    CAN_CONTROLLER_STATE[state_index].store(state as u8, Ordering::SeqCst);
    Can_ReturnType::CAN_OK
}

// =========================
// Internal MCP2515 Mapping Helpers
// =========================

fn can_tx_buffer_number(buffer: Mcp2515BufferType) -> Option<u8> {
    match buffer {
        Mcp2515BufferType::TXB0 => Some(0),
        Mcp2515BufferType::TXB1 => Some(1),
        Mcp2515BufferType::TXB2 => Some(2),
        _ => None,
    }
}

fn can_is_transmit_object(hoh: &Can_HardwareObjectConfigType) -> bool {
    hoh.object_type == Can_ObjectType::TRANSMIT
}

// =========================
// Internal Frame Helpers
// =========================

fn can_validate_pdu(pdu_info: &Can_PduType) -> Can_ReturnType {
    if pdu_info.sdu.is_null() || pdu_info.length > 8 {
        return Can_ReturnType::CAN_NOT_OK;
    }

    Can_ReturnType::CAN_OK
}

fn can_write_frame(hth: &Can_HardwareObjectConfigType, pdu_info: &Can_PduType) -> Can_ReturnType {
    if can_validate_pdu(pdu_info) != Can_ReturnType::CAN_OK {
        return Can_ReturnType::CAN_NOT_OK;
    }

    let controller_config = match can_get_controller_config(hth.controller_ref) {
        Some(config) => config,
        None => return Can_ReturnType::CAN_NOT_OK,
    };

    let tx_buffer_number = match can_tx_buffer_number(hth.mcp2515_buffer) {
        Some(buffer_number) => buffer_number,
        None => return Can_ReturnType::CAN_NOT_OK,
    };

    match mcp2515_tx_buffer_is_pending(controller_config.mcp2515_device_id, tx_buffer_number) {
        Some(true) => return Can_ReturnType::CAN_BUSY,
        Some(false) => {}
        None => return Can_ReturnType::CAN_NOT_OK,
    }

    let _ = mcp2515_abort_tx_buffer(controller_config.mcp2515_device_id, tx_buffer_number);

    let standard_id = hth.id_type == Can_IdTypeConfig::STANDARD;
    if mcp2515_write_header(
        controller_config.mcp2515_device_id,
        pdu_info.id,
        pdu_info.length,
        tx_buffer_number,
        standard_id,
    ) != MCP2515ReturnType::MCP2515_E_OK
    {
        return Can_ReturnType::CAN_NOT_OK;
    }

    let pdu_slice = unsafe { core::slice::from_raw_parts(pdu_info.sdu, pdu_info.length as usize) };
    if mcp2515_write_data(
        controller_config.mcp2515_device_id,
        tx_buffer_number,
        pdu_slice,
    ) != MCP2515ReturnType::MCP2515_E_OK
    {
        return Can_ReturnType::CAN_NOT_OK;
    }

    if mcp_2515_request_to_send(controller_config.mcp2515_device_id, tx_buffer_number)
        != MCP2515ReturnType::MCP2515_E_OK
    {
        return Can_ReturnType::CAN_NOT_OK;
    }

    Can_ReturnType::CAN_OK
}
