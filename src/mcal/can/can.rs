#![allow(dead_code)]
#![allow(non_snake_case)]
use crate::mcal::can::can_type::*;
use crate::mcal::cfg::can_cfg::*;
use crate::register::bxcan::*;
use crate::register::bxcan_type::*;
use core::sync::atomic::Ordering;

pub(crate) fn Can_GetConfig() -> Option<&'static Can_ConfigType> {
    unsafe { CAN_CONFIG_PTR }
}

pub fn Can_HwHandleTypeToBxCanControllerNumberType(
    controller_id: Can_HwHandleType,
) -> Option<BxCanControllerNumberType> {
    if let Some(config) = Can_GetConfig() {
        let controller_index = controller_id as usize;
        if controller_index < config.controllers.len() {
            return Some(config.controllers[controller_index].can_controller_number);
        }
        return None;
    }
    match controller_id {
        0 => Some(BxCanControllerNumberType::BxCan1),
        1 => Some(BxCanControllerNumberType::BxCan2),
        _ => None,
    }
}
pub(crate) fn Can_ConvertToMailboxIndex(mailbox_index: usize) -> Option<BxCanTxMailboxIndex> {
    match mailbox_index {
        0 => Some(BxCanTxMailboxIndex::MAILBOX_0),
        1 => Some(BxCanTxMailboxIndex::MAILBOX_1),
        2 => Some(BxCanTxMailboxIndex::MAILBOX_2),
        _ => None,
    }
}

fn Can_ReleaseAllRxFifo(bxcan_number: BxCanControllerNumberType) {
    let mut fifo_index: usize = 0;
    while fifo_index < 2 {
        let fifo = if fifo_index == 0 {
            BxCanRxFifoIndex::FIFO_0
        } else {
            BxCanRxFifoIndex::FIFO_1
        };
        let pending_count = bxCan_get_rx_pending_count(bxcan_number, fifo);
        let mut released_count: u8 = 0;
        while released_count < pending_count {
            bxCan_release_rx_fifo(bxcan_number, fifo);
            released_count += 1;
        }
        bxCan_clear_rx_fifo_status(bxcan_number, fifo);
        fifo_index += 1;
    }
}

fn Can_StoppedModeHandler(
    config: &Can_ConfigType,
    controller_index: usize,
    bxcan_number: BxCanControllerNumberType,
) -> Can_ReturnType {
    let controller_cfg = &config.controllers[controller_index];
    let controller_runtime = unsafe { CAN_CONTROLER_RUNTIME_STATUS[controller_index] };
    let mut mailbox_index: usize = 0;

    while mailbox_index < controller_cfg.tx_mailboxes_size as usize {
        let mailbox = match Can_ConvertToMailboxIndex(mailbox_index) {
            Some(mailbox) => mailbox,
            None => return Can_ReturnType::CAN_NOT_OK,
        };
        let tx_status_index = controller_runtime.hth_status_ref as usize + mailbox_index;
        if tx_status_index >= CAN_NB_TX_HW_OBJECTS {
            return Can_ReturnType::CAN_NOT_OK;
        }
        if unsafe { CAN_TX_HW_OBJECTS[tx_status_index].is_busy }
            || bxCan_is_transmit_requested(bxcan_number, mailbox)
        {
            if bxCan_is_transmit_requested(bxcan_number, mailbox) {
                bxCan_abort_transmission(bxcan_number, mailbox);
                let mut timeout = CAN_TIMEOUT;
                while bxCan_is_transmit_requested(bxcan_number, mailbox) {
                    if timeout == 0 {
                        return Can_ReturnType::CAN_NOT_OK;
                    }
                    timeout -= 1;
                    core::hint::spin_loop();
                }
            }
        }
        // RQCPx/TXOKx/ALSTx/TERRx may still be set even when the software
        // shadow is already free. STOP always leaves the mailbox status clean.
        bxCan_clear_transmit_status(bxcan_number, mailbox);
        mailbox_index += 1;
    }

    if !bxCan_enter_initialization(bxcan_number, CAN_TIMEOUT) {
        return Can_ReturnType::CAN_NOT_OK;
    }

    Can_ReleaseAllRxFifo(bxcan_number);
    Can_ResetRuntimeConfig(controller_cfg, controller_index);
    Can_ReturnType::CAN_OK
}
fn Can_SetMode(
    config: &Can_ConfigType,
    controller_id: Can_HwHandleType,
    controller_mode: Can_ControllerStateType,
) -> Can_ReturnType {
    if let Some(bxcan_number) = Can_HwHandleTypeToBxCanControllerNumberType(controller_id) {
        let mode_changed = match controller_mode {
            Can_ControllerStateType::CAN_CS_STARTED => {
                bxCan_exit_initialization(bxcan_number, CAN_TIMEOUT)
            }
            Can_ControllerStateType::CAN_CS_STOPPED => {
                return Can_StoppedModeHandler(config, controller_id as usize, bxcan_number);
            }
            Can_ControllerStateType::CAN_CS_SLEEP => {
                bxCan_set_operation_mode(bxcan_number, BxCanOperationMode::SLEEP);
                let mut timeout = CAN_TIMEOUT;
                while !bxCan_is_sleep_acknowledged(bxcan_number) {
                    if timeout == 0 {
                        return Can_ReturnType::CAN_NOT_OK;
                    }
                    timeout -= 1;
                    core::hint::spin_loop();
                }
                return Can_ReturnType::CAN_OK;
            }
            Can_ControllerStateType::CAN_CS_UNINIT => return Can_ReturnType::CAN_NOT_OK,
        };
        if mode_changed {
            return Can_ReturnType::CAN_OK;
        }
    }
    Can_ReturnType::CAN_NOT_OK
}

pub fn Can_GetDriverInitializationStatus() -> bool {
    CAN_DRIVER_INITIALIZED.load(Ordering::SeqCst)
}

pub fn Can_SetControllerMode(
    controller_id: Can_HwHandleType,
    controller_mode: Can_ControllerStateType,
) -> Can_ReturnType {
    if !Can_GetDriverInitializationStatus() {
        return Can_ReturnType::CAN_NOT_OK;
    }
    let config = match Can_GetConfig() {
        Some(config) => config,
        None => return Can_ReturnType::CAN_NOT_OK,
    };
    let controller_index = controller_id as usize;
    if controller_index >= config.controllers.len()
        || controller_index >= CAN_NB_CONTROLLERS
        || controller_mode == Can_ControllerStateType::CAN_CS_UNINIT
    {
        return Can_ReturnType::CAN_NOT_OK;
    }
    let current_mode = unsafe { CAN_CONTROLER_RUNTIME_STATUS[controller_index].controller_state };
    if current_mode == controller_mode {
        return Can_ReturnType::CAN_NOT_OK;
    }
    let transition_allowed = matches!(
        (current_mode, controller_mode),
        (
            Can_ControllerStateType::CAN_CS_STOPPED,
            Can_ControllerStateType::CAN_CS_STARTED
        ) | (
            Can_ControllerStateType::CAN_CS_STARTED,
            Can_ControllerStateType::CAN_CS_STOPPED
        ) | (
            Can_ControllerStateType::CAN_CS_STOPPED,
            Can_ControllerStateType::CAN_CS_SLEEP
        ) | (
            Can_ControllerStateType::CAN_CS_SLEEP,
            Can_ControllerStateType::CAN_CS_STOPPED
        )
    );
    if !transition_allowed {
        return Can_ReturnType::CAN_NOT_OK;
    }
    let ret = Can_SetMode(config, controller_id, controller_mode);
    if ret == Can_ReturnType::CAN_OK {
        unsafe {
            CAN_CONTROLER_RUNTIME_STATUS[controller_index].controller_state = controller_mode;
        }
        return Can_ReturnType::CAN_OK;
    }
    Can_ReturnType::CAN_NOT_OK
}
fn Can_InitController(controller_cfg: &Can_ControllerConfigType) -> Can_ReturnType {
    let bxcan_number = controller_cfg.can_controller_number;
    bxCan_enable_peripheral_clock(bxcan_number);
    bxCan_reset_peripheral(bxcan_number);
    if !bxCan_enter_initialization(bxcan_number, CAN_TIMEOUT) {
        return Can_ReturnType::CAN_NOT_OK;
    }
    if !bxCan_set_baudrate(bxcan_number, controller_cfg.baudrate.bit_timing) {
        return Can_ReturnType::CAN_NOT_OK;
    }
    Can_ReturnType::CAN_OK
}

pub(crate) fn Can_GetHardwareObject(
    config: &Can_ConfigType,
    object_id: Can_HwHandleType,
) -> Option<&Can_HardwareObjectConfigType> {
    let mut index: usize = 0;
    while index < config.hardware_objects.len() {
        let hardware_object = &config.hardware_objects[index];
        if hardware_object.object_id == object_id {
            return Some(hardware_object);
        }
        index += 1;
    }
    None
}

fn Can_EncodeBxCan32BitMaskFilter(
    filter: &Can_HwFilterType,
    id_type: Can_IdTypeType,
) -> Option<(u32, u32)> {
    match id_type {
        Can_IdTypeType::STANDARD => {
            if filter.hw_filter_code > BXCAN_STANDARD_ID_MASK
                || filter.hw_filter_mask > BXCAN_STANDARD_ID_MASK
            {
                return None;
            }

            let register_1 = filter.hw_filter_code << BXCAN_STANDARD_ID_SHIFT;
            let register_2 = (filter.hw_filter_mask << BXCAN_STANDARD_ID_SHIFT)
                | BXCAN_FILTER_IDE_BIT
                | BXCAN_FILTER_RTR_BIT;
            Some((register_1, register_2))
        }
        Can_IdTypeType::EXTENDED => {
            if filter.hw_filter_code > BXCAN_EXTENDED_ID_MASK
                || filter.hw_filter_mask > BXCAN_EXTENDED_ID_MASK
            {
                return None;
            }

            let register_1 =
                (filter.hw_filter_code << BXCAN_EXTENDED_ID_SHIFT) | BXCAN_FILTER_IDE_BIT;
            let register_2 = (filter.hw_filter_mask << BXCAN_EXTENDED_ID_SHIFT)
                | BXCAN_FILTER_IDE_BIT
                | BXCAN_FILTER_RTR_BIT;
            Some((register_1, register_2))
        }
        Can_IdTypeType::MIXED => None,
    }
}

fn Can_IsFilterBankOwnedByController(
    controller: BxCanControllerNumberType,
    filter_bank: u8,
    first_can2_filter_bank: u8,
) -> bool {
    match controller {
        BxCanControllerNumberType::BxCan1 => filter_bank < first_can2_filter_bank,
        BxCanControllerNumberType::BxCan2 => filter_bank >= first_can2_filter_bank,
    }
}

fn Can_ValidateBxCanFilterConfiguration(config: &Can_ConfigType) -> Can_ReturnType {
    if config.bxcan.first_can2_filter_bank > BXCAN_FILTER_BANK_COUNT {
        return Can_ReturnType::CAN_NOT_OK;
    }

    let mut filter_index: usize = 0;
    while filter_index < config.bxcan.filter_banks.len() {
        let filter_bank = &config.bxcan.filter_banks[filter_index];
        if filter_bank.filter_bank >= BXCAN_FILTER_BANK_COUNT
            || filter_bank.filter_match_index != filter_bank.filter_bank
            || filter_bank.filter_mode != BxCanFilterMode::MASK
            || filter_bank.filter_scale != BxCanFilterScale::SCALE_32_BIT
        {
            return Can_ReturnType::CAN_NOT_OK;
        }

        let controller_index = filter_bank.controller_ref as usize;
        if controller_index >= config.controllers.len() {
            return Can_ReturnType::CAN_NOT_OK;
        }
        let controller = config.controllers[controller_index].can_controller_number;
        if !Can_IsFilterBankOwnedByController(
            controller,
            filter_bank.filter_bank,
            config.bxcan.first_can2_filter_bank,
        ) {
            return Can_ReturnType::CAN_NOT_OK;
        }

        let hardware_object = match Can_GetHardwareObject(config, filter_bank.hrh) {
            Some(hardware_object) => hardware_object,
            None => return Can_ReturnType::CAN_NOT_OK,
        };
        if hardware_object.object_type != Can_ObjectType::RECEIVE
            || hardware_object.controller_ref != filter_bank.controller_ref
            || Can_EncodeBxCan32BitMaskFilter(&filter_bank.filter, hardware_object.id_type)
                .is_none()
            || !matches!(
                (hardware_object.rx_buffer_type, filter_bank.fifo),
                (Can_RxBufferType::FIFO0, BxCanFilterFifo::FIFO0)
                    | (Can_RxBufferType::FIFO1, BxCanFilterFifo::FIFO1)
                    | (Can_RxBufferType::RX_ALL, _)
            )
        {
            return Can_ReturnType::CAN_NOT_OK;
        }

        let mut previous_index: usize = 0;
        while previous_index < filter_index {
            let previous = &config.bxcan.filter_banks[previous_index];
            if previous.filter_bank == filter_bank.filter_bank
                || (previous.controller_ref == filter_bank.controller_ref
                    && previous.filter_match_index == filter_bank.filter_match_index)
            {
                return Can_ReturnType::CAN_NOT_OK;
            }
            previous_index += 1;
        }

        filter_index += 1;
    }
    Can_ReturnType::CAN_OK
}

fn Can_ConfigureBxCanFilters(config: &Can_ConfigType) -> Can_ReturnType {
    bxCan_filter_enter_initialization();
    let mut configuration_ok =
        bxCan_filter_set_can2_start_bank(config.bxcan.first_can2_filter_bank);
    let mut filter_index: usize = 0;

    while configuration_ok && filter_index < config.bxcan.filter_banks.len() {
        let filter_bank = &config.bxcan.filter_banks[filter_index];
        let hardware_object = match Can_GetHardwareObject(config, filter_bank.hrh) {
            Some(hardware_object) => hardware_object,
            None => {
                configuration_ok = false;
                break;
            }
        };
        let (register_1, register_2) =
            match Can_EncodeBxCan32BitMaskFilter(&filter_bank.filter, hardware_object.id_type) {
                Some(registers) => registers,
                None => {
                    configuration_ok = false;
                    break;
                }
            };

        configuration_ok = bxCan_filter_set_bank_active(filter_bank.filter_bank, false)
            && bxCan_filter_set_bank_mode(filter_bank.filter_bank, filter_bank.filter_mode)
            && bxCan_filter_set_bank_scale(filter_bank.filter_bank, filter_bank.filter_scale)
            && bxCan_filter_set_bank_fifo(filter_bank.filter_bank, filter_bank.fifo)
            && bxCan_filter_write_bank(filter_bank.filter_bank, register_1, register_2)
            && bxCan_filter_set_bank_active(filter_bank.filter_bank, true);
        filter_index += 1;
    }

    bxCan_filter_leave_initialization();
    if configuration_ok {
        Can_ReturnType::CAN_OK
    } else {
        Can_ReturnType::CAN_NOT_OK
    }
}
fn Can_ResetRuntimeConfig(controller_cfg: &Can_ControllerConfigType, controller_index: usize) {
    unsafe {
        /* Reset Controller Runtime Status */
        CAN_CONTROLER_RUNTIME_STATUS[controller_index].error_state =
            Can_ErrorStateType::CAN_ERRORSTATE_ACTIVE;
        CAN_CONTROLER_RUNTIME_STATUS[controller_index].busoff_status = Can_ReturnType::CAN_NOT_OK;
        let hrh_status_ref = CAN_CONTROLER_RUNTIME_STATUS[controller_index].hrh_status_ref as usize;
        let hth_status_ref = CAN_CONTROLER_RUNTIME_STATUS[controller_index].hth_status_ref as usize;
        let rx_status_end = hrh_status_ref + controller_cfg.rx_fifo_size as usize;
        let tx_status_end = hth_status_ref + controller_cfg.tx_mailboxes_size as usize;
        /* Reset Rx HW Object Status */
        let mut rx_status_index = hrh_status_ref;
        while rx_status_index < rx_status_end && rx_status_index < CAN_NB_RX_HW_OBJECTS {
            CAN_RX_HW_OBJECTS[rx_status_index].curr_rx_fifo =
                (rx_status_index - hrh_status_ref) as u8;
            CAN_RX_HW_OBJECTS[rx_status_index].is_busy = false;
            CAN_RX_HW_OBJECTS[rx_status_index].reception_status = Can_ReturnType::CAN_NOT_OK;
            rx_status_index += 1;
        }

        /* Reset Tx HW Object Status */
        let mut tx_status_index = hth_status_ref;
        while tx_status_index < tx_status_end && tx_status_index < CAN_NB_TX_HW_OBJECTS {
            CAN_TX_HW_OBJECTS[tx_status_index].mailbox_index =
                (tx_status_index - hth_status_ref) as u8;
            CAN_TX_HW_OBJECTS[tx_status_index].hth = 0;
            CAN_TX_HW_OBJECTS[tx_status_index].sw_pdu_handle = 0;
            CAN_TX_HW_OBJECTS[tx_status_index].is_busy = false;
            CAN_TX_HW_OBJECTS[tx_status_index].transmission_status = Can_ReturnType::CAN_NOT_OK;
            tx_status_index += 1;
        }
    }
}
pub fn Can_Init(config: *const Can_ConfigType) {
    if config.is_null() {
        return;
    }
    if Can_GetDriverInitializationStatus() {
        return;
    }

    let config_ptr = unsafe { &*config };
    if config_ptr.controllers.is_empty() || config_ptr.controllers.len() > CAN_NB_CONTROLLERS {
        return;
    }

    let mut runtime_index: usize = 0;
    while runtime_index < config_ptr.controllers.len() {
        let runtime_status = unsafe { CAN_CONTROLER_RUNTIME_STATUS[runtime_index] };
        // These are ranges in the generated global shadow-status arrays, not
        // bxCAN mailbox/FIFO numbers. Keep the bounds checks: without them the
        // reset loops below could index beyond the generated arrays.
        let tx_status_slot_end = runtime_status.hth_status_ref as usize
            + config_ptr.controllers[runtime_index].tx_mailboxes_size as usize;
        let rx_status_slot_end = runtime_status.hrh_status_ref as usize
            + config_ptr.controllers[runtime_index].rx_fifo_size as usize;
        if config_ptr.controllers[runtime_index].tx_mailboxes_size > 3
            || config_ptr.controllers[runtime_index].rx_fifo_size > 2
            || tx_status_slot_end > CAN_NB_TX_HW_OBJECTS
            || rx_status_slot_end > CAN_NB_RX_HW_OBJECTS
        {
            return;
        }
        let mut previous_controller_index: usize = 0;
        while previous_controller_index < runtime_index {
            if config_ptr.controllers[previous_controller_index].can_controller_number
                == config_ptr.controllers[runtime_index].can_controller_number
            {
                return;
            }
            previous_controller_index += 1;
        }
        runtime_index += 1;
    }

    let mut hardware_object_index: usize = 0;
    while hardware_object_index < config_ptr.hardware_objects.len() {
        let hardware_object = &config_ptr.hardware_objects[hardware_object_index];
        if hardware_object.controller_ref as usize >= config_ptr.controllers.len()
            || hardware_object.hw_object_count == 0
            || hardware_object.id_type == Can_IdTypeType::MIXED
        {
            return;
        }
        match hardware_object.object_type {
            Can_ObjectType::TRANSMIT => {
                if hardware_object.hw_object_count
                    > config_ptr.controllers[hardware_object.controller_ref as usize]
                        .tx_mailboxes_size
                {
                    return;
                }
            }
            Can_ObjectType::RECEIVE => {
                if hardware_object.hw_object_count
                    > config_ptr.controllers[hardware_object.controller_ref as usize].rx_fifo_size
                {
                    return;
                }
                let mut filter_index: usize = 0;
                let mut filter_found = false;
                while filter_index < config_ptr.bxcan.filter_banks.len() {
                    if config_ptr.bxcan.filter_banks[filter_index].hrh == hardware_object.object_id
                    {
                        filter_found = true;
                        break;
                    }
                    filter_index += 1;
                }
                if !filter_found {
                    return;
                }
            }
        }
        let mut previous_index: usize = 0;
        while previous_index < hardware_object_index {
            if config_ptr.hardware_objects[previous_index].object_id == hardware_object.object_id {
                return;
            }
            previous_index += 1;
        }
        hardware_object_index += 1;
    }
    if Can_ValidateBxCanFilterConfiguration(config_ptr) != Can_ReturnType::CAN_OK {
        return;
    }
    let mut initialization_ok = Can_ReturnType::CAN_OK;
    let mut controller_index: usize = 0;

    while initialization_ok == Can_ReturnType::CAN_OK
        && controller_index < config_ptr.controllers.len()
    {
        if Can_InitController(&config_ptr.controllers[controller_index]) != Can_ReturnType::CAN_OK {
            initialization_ok = Can_ReturnType::CAN_NOT_OK;
        } else {
            Can_ResetRuntimeConfig(&config_ptr.controllers[controller_index], controller_index);
            unsafe {
                CAN_CONTROLER_RUNTIME_STATUS[controller_index].controller_state =
                    Can_ControllerStateType::CAN_CS_STOPPED;
            }
        }
        controller_index += 1;
    }

    if initialization_ok == Can_ReturnType::CAN_OK {
        initialization_ok = Can_ConfigureBxCanFilters(config_ptr);
    }

    if initialization_ok == Can_ReturnType::CAN_OK {
        unsafe {
            CAN_CONFIG_PTR = Some(config_ptr);
        }
        CAN_DRIVER_INITIALIZED.store(true, Ordering::SeqCst);
    } else {
        let mut reset_index: usize = 0;
        while reset_index < controller_index {
            unsafe {
                CAN_CONTROLER_RUNTIME_STATUS[reset_index].controller_state =
                    Can_ControllerStateType::CAN_CS_UNINIT;
            }
            reset_index += 1;
        }
    }
}

pub fn Can_GetControllerState(controller_index: usize) -> Can_ControllerStateType {
    if !Can_GetDriverInitializationStatus() || controller_index >= CAN_NB_CONTROLLERS {
        return Can_ControllerStateType::CAN_CS_UNINIT;
    }
    unsafe { CAN_CONTROLER_RUNTIME_STATUS[controller_index].controller_state }
}
