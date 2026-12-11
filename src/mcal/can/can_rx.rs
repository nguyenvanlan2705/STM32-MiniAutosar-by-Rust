#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::bsw::common_type::PduInfoType;
use crate::mcal::can::can::*;
use crate::mcal::can::can_type::*;
use crate::register::bxcan::*;
use crate::register::bxcan_type::*;
use core::sync::atomic::{AtomicUsize, Ordering};

/// A bxCAN receive FIFO can contain at most three pending frames. Taking a
/// snapshot and bounding the work prevents continuous traffic from keeping a
/// cooperative scheduler in this main function indefinitely.
pub const CAN_RX_MAX_FRAMES_PER_FIFO_PER_CYCLE: u8 = 3;

pub type Can_RxIndicationType = fn(&Can_HwType, &PduInfoType);

static CAN_RX_INDICATION: AtomicUsize = AtomicUsize::new(0);

/// Registers the synchronous upper-layer receive indication used by the
/// polling driver. Passing `None` detaches the current indication.
pub fn Can_RegisterRxIndication(indication: Option<Can_RxIndicationType>) {
    CAN_RX_INDICATION.store(
        indication.map_or(0, |callback| callback as usize),
        Ordering::Release,
    );
}

fn Can_GetRxIndication() -> Option<Can_RxIndicationType> {
    let indication = CAN_RX_INDICATION.load(Ordering::Acquire);
    if indication == 0 {
        None
    } else {
        Some(unsafe { core::mem::transmute::<usize, Can_RxIndicationType>(indication) })
    }
}

fn Can_RxBufferAcceptsFifo(rx_buffer_type: Can_RxBufferType, fifo: BxCanFilterFifo) -> bool {
    matches!(
        (rx_buffer_type, fifo),
        (Can_RxBufferType::FIFO0, BxCanFilterFifo::FIFO0)
            | (Can_RxBufferType::FIFO1, BxCanFilterFifo::FIFO1)
            | (Can_RxBufferType::RX_ALL, _)
    )
}

fn Can_ResolveHrhFromFilterMatchIndexAndFifo(
    config: &Can_ConfigType,
    controller_ref: u8,
    filter_match_index: u8,
    fifo: BxCanFilterFifo,
) -> Option<Can_HwHandleType> {
    let mut index: usize = 0;
    while index < config.bxcan.filter_banks.len() {
        let filter_bank = &config.bxcan.filter_banks[index];
        if filter_bank.controller_ref == controller_ref
            && filter_bank.filter_match_index == filter_match_index
            && filter_bank.fifo == fifo
        {
            let hardware_object = Can_GetHardwareObject(config, filter_bank.hrh)?;
            if hardware_object.object_type == Can_ObjectType::RECEIVE
                && hardware_object.controller_ref == controller_ref
                && Can_RxBufferAcceptsFifo(hardware_object.rx_buffer_type, fifo)
            {
                return Some(filter_bank.hrh);
            }
            return None;
        }
        index += 1;
    }
    None
}

/// Resolves bxCAN receive metadata to the AUTOSAR Hardware Receive Handle.
///
/// FMI is hardware metadata and is intentionally not exposed as an HRH. The
/// generated mapping is also qualified by controller because CAN1 and CAN2 may
/// produce the same filter-match index.
pub fn Can_ResolveHrhFromFilterMatchIndex(
    config: &Can_ConfigType,
    controller_ref: u8,
    filter_match_index: u8,
) -> Option<Can_HwHandleType> {
    let mut index: usize = 0;
    while index < config.bxcan.filter_banks.len() {
        let filter_bank = &config.bxcan.filter_banks[index];
        if filter_bank.controller_ref == controller_ref
            && filter_bank.filter_match_index == filter_match_index
        {
            let hardware_object = Can_GetHardwareObject(config, filter_bank.hrh)?;
            if hardware_object.object_type == Can_ObjectType::RECEIVE
                && hardware_object.controller_ref == controller_ref
                && Can_RxBufferAcceptsFifo(hardware_object.rx_buffer_type, filter_bank.fifo)
            {
                return Some(filter_bank.hrh);
            }
            return None;
        }
        index += 1;
    }
    None
}

fn Can_ProcessRxFifo(
    config: &Can_ConfigType,
    controller_index: usize,
    bxcan_number: BxCanControllerNumberType,
    fifo_index: BxCanRxFifoIndex,
    configured_fifo: BxCanFilterFifo,
) {
    let pending_count = bxCan_get_rx_pending_count(bxcan_number, fifo_index);
    let pending_at_entry = if pending_count > CAN_RX_MAX_FRAMES_PER_FIFO_PER_CYCLE {
        CAN_RX_MAX_FRAMES_PER_FIFO_PER_CYCLE
    } else {
        pending_count
    };
    let mut drained: u8 = 0;

    while drained < pending_at_entry {
        let rx_message = match bxCan_read_rx_fifo(bxcan_number, fifo_index) {
            Some(message) => message,
            None => break,
        };

        // RFOM must be written for every frame read, including frames with an
        // invalid/unconfigured FMI. Otherwise one bad frame blocks the FIFO.
        bxCan_release_rx_fifo(bxcan_number, fifo_index);
        drained += 1;

        let hrh = match Can_ResolveHrhFromFilterMatchIndexAndFifo(
            config,
            controller_index as u8,
            rx_message.filter_match_index,
            configured_fifo,
        ) {
            Some(hrh) => hrh,
            None => continue,
        };

        // Classical CAN payloads are at most eight bytes even though the DLC
        // register field can contain values up to 15.
        let dlc = if rx_message.rx_frame.dlc > 8 {
            8
        } else {
            rx_message.rx_frame.dlc
        };
        let pdu_info = PduInfoType {
            data: rx_message.rx_frame.data.as_ptr(),
            length: dlc as u32,
        };
        let rx_mailbox_info = Can_HwType {
            CanId: rx_message.rx_frame.id,
            Hoh: hrh,
            ControllerId: controller_index as u8,
        };

        if let Some(rx_indication) = Can_GetRxIndication() {
            rx_indication(&rx_mailbox_info, &pdu_info);
        }
    }
}

pub fn Can_MainFunction_Read() {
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
        if controller_config.rx_processing_type == Can_RxProcessingType::CAN_RX_PROCESSING_POLLING
            && Can_GetControllerState(controller_index) == Can_ControllerStateType::CAN_CS_STARTED
        {
            let bxcan_number = controller_config.can_controller_number;

            // Hardware FIFO order is the source of truth. FMI is resolved only
            // after the head frame has been read from FIFO0, then FIFO1.
            Can_ProcessRxFifo(
                config,
                controller_index,
                bxcan_number,
                BxCanRxFifoIndex::FIFO_0,
                BxCanFilterFifo::FIFO0,
            );
            Can_ProcessRxFifo(
                config,
                controller_index,
                bxcan_number,
                BxCanRxFifoIndex::FIFO_1,
                BxCanFilterFifo::FIFO1,
            );
        }
        controller_index += 1;
    }
}
