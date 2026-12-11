#![allow(dead_code)]
#![allow(non_snake_case)]
use crate::register::bxcan_type::*;
use crate::register::rcc_type::*;

pub fn bxCan_enable_peripheral_clock(bxcan_number: BxCanControllerNumberType) {
    let rcc = get_rcc_register();
    unsafe {
        if bxcan_number == BxCanControllerNumberType::BxCan1 {
            core::ptr::write_volatile(
                &mut rcc.rcc_apb1enr as *mut u32,
                core::ptr::read_volatile(&rcc.rcc_apb1enr as *const u32) | 1 << 25,
            );
        } else {
            core::ptr::write_volatile(
                &mut rcc.rcc_apb1enr as *mut u32,
                core::ptr::read_volatile(&rcc.rcc_apb1enr as *const u32) | 0b11 << 25,
            );
        }
        // Read-back guarantees that the APB clock write has reached RCC before
        // the first access to the CAN peripheral.
        let _ = core::ptr::read_volatile(&rcc.rcc_apb1enr as *const u32);
    };
}

pub fn bxCan_reset_peripheral(bxcan_number: BxCanControllerNumberType) {
    let rcc = get_rcc_register();
    let reset_mask = match bxcan_number {
        BxCanControllerNumberType::BxCan1 => 1 << 25,
        BxCanControllerNumberType::BxCan2 => 1 << 26,
    };

    unsafe {
        let apb1rstr = core::ptr::read_volatile(&rcc.rcc_apb1rstr as *const u32);
        core::ptr::write_volatile(&mut rcc.rcc_apb1rstr as *mut u32, apb1rstr | reset_mask);
        let _ = core::ptr::read_volatile(&rcc.rcc_apb1rstr as *const u32);
        core::ptr::write_volatile(&mut rcc.rcc_apb1rstr as *mut u32, apb1rstr & !reset_mask);
        let _ = core::ptr::read_volatile(&rcc.rcc_apb1rstr as *const u32);
    }
}
fn bxCan_get_controller_baseaddr(
    bxcan_number: BxCanControllerNumberType,
) -> *mut BxCanControllerRegisters {
    match bxcan_number {
        BxCanControllerNumberType::BxCan1 => bxcan1_registers_no_filter(),
        BxCanControllerNumberType::BxCan2 => bxcan2_registers(),
    }
}

const BXCAN_MCR_INRQ: u32 = 1 << 0;
const BXCAN_MCR_SLEEP: u32 = 1 << 1;
const BXCAN_MSR_INAK: u32 = 1 << 0;
const BXCAN_MSR_SLAK: u32 = 1 << 1;

pub fn bxCan_set_operation_mode(
    bxcan_number: BxCanControllerNumberType,
    operation_mode: BxCanOperationMode,
) {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        let mcr = core::ptr::read_volatile(&(*bxcan).control.mcr as *const u32);
        let new_mcr = match operation_mode {
            BxCanOperationMode::INITIALIZATION => (mcr & !BXCAN_MCR_SLEEP) | BXCAN_MCR_INRQ,
            BxCanOperationMode::NORMAL => mcr & !(BXCAN_MCR_INRQ | BXCAN_MCR_SLEEP),
            BxCanOperationMode::SLEEP => (mcr & !BXCAN_MCR_INRQ) | BXCAN_MCR_SLEEP,
        };
        core::ptr::write_volatile(&mut (*bxcan).control.mcr as *mut u32, new_mcr);
    }
}
pub fn bxCan_enter_initialization(controller: BxCanControllerNumberType, mut timeout: u32) -> bool {
    bxCan_set_operation_mode(controller, BxCanOperationMode::INITIALIZATION);

    while !bxCan_is_initialization_acknowledged(controller) {
        if timeout == 0 {
            return false;
        }
        timeout -= 1;
        core::hint::spin_loop();
    }

    true
}

pub fn bxCan_exit_initialization(controller: BxCanControllerNumberType, mut timeout: u32) -> bool {
    bxCan_set_operation_mode(controller, BxCanOperationMode::NORMAL);

    while bxCan_is_initialization_acknowledged(controller) {
        if timeout == 0 {
            return false;
        }
        timeout -= 1;
        core::hint::spin_loop();
    }

    true
}
pub fn bxCan_is_initialization_acknowledged(bxcan_number: BxCanControllerNumberType) -> bool {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe { core::ptr::read_volatile(&(*bxcan).control.msr as *const u32) & BXCAN_MSR_INAK != 0 }
}

pub fn bxCan_is_sleep_acknowledged(bxcan_number: BxCanControllerNumberType) -> bool {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe { core::ptr::read_volatile(&(*bxcan).control.msr as *const u32) & BXCAN_MSR_SLAK != 0 }
}

pub fn bxCan_read_master_control(bxcan_number: BxCanControllerNumberType) -> u32 {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe { core::ptr::read_volatile(&raw const (*bxcan).control.mcr) }
}

pub fn bxCan_read_master_status(bxcan_number: BxCanControllerNumberType) -> u32 {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe { core::ptr::read_volatile(&raw const (*bxcan).control.msr) }
}
pub fn bxCan_set_debug_mode(bxcan_number: BxCanControllerNumberType, debug_mode: BxCanDebugMode) {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        let mode_bits = match debug_mode {
            BxCanDebugMode::NORMAL => 0,
            BxCanDebugMode::SILENT => 1 << 31,
            BxCanDebugMode::LOOPBACK => 1 << 30,
            BxCanDebugMode::SILENT_LOOPBACK => (1 << 31) | (1 << 30),
        };
        let btr = core::ptr::read_volatile(&(*bxcan).control.btr as *const u32);
        core::ptr::write_volatile(
            &mut (*bxcan).control.btr as *mut u32,
            (btr & !((1 << 31) | (1 << 30))) | mode_bits,
        );
    }
}
/* TQ_per_bit = 1 + TS1 + TS2
   Sampling point = (1 + TS1) / TQ_per_bit
   Can baudrate = PCLK1 / (Baudrate prescaler * TQ_per_bit)
*/
pub fn bxCan_set_baudrate(
    bxcan_number: BxCanControllerNumberType,
    bit_timing: BxCanBitTiming,
) -> bool {
    if bit_timing.prescaler == 0
        || bit_timing.prescaler > 1024
        || bit_timing.time_segment_1 == 0
        || bit_timing.time_segment_1 > 16
        || bit_timing.time_segment_2 == 0
        || bit_timing.time_segment_2 > 8
        || bit_timing.sync_jump_width == 0
        || bit_timing.sync_jump_width > 4
        || bit_timing.sync_jump_width > bit_timing.time_segment_2
    {
        return false;
    }

    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        let debug_mode =
            core::ptr::read_volatile(&(*bxcan).control.btr as *const u32) & ((1 << 31) | (1 << 30));
        core::ptr::write_volatile(
            &mut (*bxcan).control.btr as *mut u32,
            debug_mode
                | (((bit_timing.prescaler - 1) & 0x03FF) as u32)
                | (((bit_timing.time_segment_1 - 1) & 0x0F) as u32) << 16
                | (((bit_timing.time_segment_2 - 1) & 0x07) as u32) << 20
                | (((bit_timing.sync_jump_width - 1) & 0x03) as u32) << 24,
        );
    }
    true
}

const BXCAN_FMR_FINIT: u32 = 1 << 0;
const BXCAN_FMR_CAN2SB_MASK: u32 = 0x3F << 8;

fn bxCan_filter_bank_mask(bank: u8) -> Option<u32> {
    if bank < BXCAN_FILTER_BANK_COUNT {
        Some(1u32 << bank)
    } else {
        None
    }
}

unsafe fn bxCan_modify_register(register: *mut u32, clear_mask: u32, set_mask: u32) {
    let value = unsafe { core::ptr::read_volatile(register) };
    unsafe { core::ptr::write_volatile(register, (value & !clear_mask) | set_mask) };
}

pub fn bxCan_filter_enter_initialization() {
    let filters = bxcan_filter_registers();
    unsafe {
        bxCan_modify_register(&raw mut (*filters).fmr, 0, BXCAN_FMR_FINIT);
    }
}

pub fn bxCan_filter_leave_initialization() {
    let filters = bxcan_filter_registers();
    unsafe {
        bxCan_modify_register(&raw mut (*filters).fmr, BXCAN_FMR_FINIT, 0);
    }
}

/// Selects the first filter bank owned by CAN2. Valid values are 0..=28.
pub fn bxCan_filter_set_can2_start_bank(first_can2_bank: u8) -> bool {
    if first_can2_bank > BXCAN_FILTER_BANK_COUNT {
        return false;
    }

    let filters = bxcan_filter_registers();
    unsafe {
        bxCan_modify_register(
            &raw mut (*filters).fmr,
            BXCAN_FMR_CAN2SB_MASK,
            (first_can2_bank as u32) << 8,
        );
    }
    true
}

pub fn bxCan_filter_set_bank_active(bank: u8, active: bool) -> bool {
    let bank_mask = match bxCan_filter_bank_mask(bank) {
        Some(mask) => mask,
        None => return false,
    };
    let filters = bxcan_filter_registers();

    unsafe {
        if active {
            bxCan_modify_register(&raw mut (*filters).fa1r, 0, bank_mask);
        } else {
            bxCan_modify_register(&raw mut (*filters).fa1r, bank_mask, 0);
        }
    }
    true
}

pub fn bxCan_filter_set_bank_mode(bank: u8, mode: BxCanFilterMode) -> bool {
    let bank_mask = match bxCan_filter_bank_mask(bank) {
        Some(mask) => mask,
        None => return false,
    };
    let filters = bxcan_filter_registers();

    unsafe {
        match mode {
            BxCanFilterMode::MASK => bxCan_modify_register(&raw mut (*filters).fm1r, bank_mask, 0),
            BxCanFilterMode::LIST => bxCan_modify_register(&raw mut (*filters).fm1r, 0, bank_mask),
        }
    }
    true
}

pub fn bxCan_filter_set_bank_scale(bank: u8, scale: BxCanFilterScale) -> bool {
    let bank_mask = match bxCan_filter_bank_mask(bank) {
        Some(mask) => mask,
        None => return false,
    };
    let filters = bxcan_filter_registers();

    unsafe {
        match scale {
            BxCanFilterScale::SCALE_16_BIT => {
                bxCan_modify_register(&raw mut (*filters).fs1r, bank_mask, 0)
            }
            BxCanFilterScale::SCALE_32_BIT => {
                bxCan_modify_register(&raw mut (*filters).fs1r, 0, bank_mask)
            }
        }
    }
    true
}

pub fn bxCan_filter_set_bank_fifo(bank: u8, fifo: BxCanFilterFifo) -> bool {
    let bank_mask = match bxCan_filter_bank_mask(bank) {
        Some(mask) => mask,
        None => return false,
    };
    let filters = bxcan_filter_registers();

    unsafe {
        match fifo {
            BxCanFilterFifo::FIFO0 => {
                bxCan_modify_register(&raw mut (*filters).ffa1r, bank_mask, 0)
            }
            BxCanFilterFifo::FIFO1 => {
                bxCan_modify_register(&raw mut (*filters).ffa1r, 0, bank_mask)
            }
        }
    }
    true
}

pub fn bxCan_filter_write_bank(bank: u8, register_1: u32, register_2: u32) -> bool {
    if bxCan_filter_bank_mask(bank).is_none() {
        return false;
    }
    let filters = bxcan_filter_registers();

    unsafe {
        core::ptr::write_volatile(&raw mut (*filters).banks[bank as usize].fr1, register_1);
        core::ptr::write_volatile(&raw mut (*filters).banks[bank as usize].fr2, register_2);
    }
    true
}
const BXCAN_TSR_TME0: u32 = 1 << 26;
const BXCAN_TSR_TME1: u32 = 1 << 27;
const BXCAN_TSR_TME2: u32 = 1 << 28;

pub fn bxCan_check_empty_tx_mailbox(
    bxcan_number: BxCanControllerNumberType,
) -> Option<BxCanTxMailboxIndex> {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        let tsr = core::ptr::read_volatile(&(*bxcan).control.tsr);
        if tsr & BXCAN_TSR_TME0 != 0 {
            return Some(BxCanTxMailboxIndex::MAILBOX_0);
        }
        if tsr & BXCAN_TSR_TME1 != 0 {
            return Some(BxCanTxMailboxIndex::MAILBOX_1);
        }
        if tsr & BXCAN_TSR_TME2 != 0 {
            return Some(BxCanTxMailboxIndex::MAILBOX_2);
        }
    }
    None
}
pub fn bxCan_write_header(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
    id: u32,
    is_extended_id: bool,
    is_rtr: bool,
) -> bool {
    if (!is_extended_id && id > 0x7FF) || (is_extended_id && id > 0x1FFF_FFFF) {
        return false;
    }

    let mut tir = if is_extended_id {
        (id << 3) | (1 << 2)
    } else {
        id << 21
    };
    if is_rtr {
        tir |= 1 << 1;
    }

    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        core::ptr::write_volatile(&raw mut (*bxcan).tx[mailbox_index as usize].tir, tir);
    }
    true
}

pub fn bxCan_write_data_length_code(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
    dlc: u8,
) -> bool {
    if dlc > 8 {
        return false;
    }
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        let mut dtr = core::ptr::read_volatile(&raw mut (*bxcan).tx[mailbox_index as usize].tdtr);
        dtr &= !0x0F;
        dtr |= (dlc & 0x0F) as u32;
        core::ptr::write_volatile(&raw mut (*bxcan).tx[mailbox_index as usize].tdtr, dtr);
    }
    true
}
const BXCAN_MAILBOX_COUNT: u8 = 3;
pub fn bxCan_write_data(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
    data: &[u8; 8],
) -> bool {
    /* Validate that the mailbox index is valid. */
    if mailbox_index as u8 >= BXCAN_MAILBOX_COUNT {
        return false;
    }
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        /* Data low */
        let data_low = (data[0] as u32)
            | ((data[1] as u32) << 8)
            | ((data[2] as u32) << 16)
            | ((data[3] as u32) << 24);
        core::ptr::write_volatile(&raw mut (*bxcan).tx[mailbox_index as usize].tdlr, data_low);
        /* Data high */
        let data_high = (data[4] as u32)
            | ((data[5] as u32) << 8)
            | ((data[6] as u32) << 16)
            | ((data[7] as u32) << 24);
        core::ptr::write_volatile(&raw mut (*bxcan).tx[mailbox_index as usize].tdhr, data_high);
    }
    true
}
pub fn bxCan_request_transmission(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
) {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        let tir = core::ptr::read_volatile(&raw const (*bxcan).tx[mailbox_index as usize].tir);
        core::ptr::write_volatile(
            &raw mut (*bxcan).tx[mailbox_index as usize].tir,
            tir | (1 << 0),
        );
    }
}

pub fn bxCan_is_transmit_requested(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
) -> bool {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        let tir = core::ptr::read_volatile(&raw mut (*bxcan).tx[mailbox_index as usize].tir);
        (tir & (1 << 0)) != 0
    }
}

pub fn bxCan_is_transmit_completed(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
) -> bool {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        /* Check TXxOK bit in  CAN_TSR*/
        match mailbox_index {
            BxCanTxMailboxIndex::MAILBOX_0 => {
                let tsr = core::ptr::read_volatile(&raw mut (*bxcan).control.tsr);
                (tsr & (1 << 1)) != 0
            }
            BxCanTxMailboxIndex::MAILBOX_1 => {
                let tsr = core::ptr::read_volatile(&raw mut (*bxcan).control.tsr);
                (tsr & (1 << 9)) != 0
            }
            BxCanTxMailboxIndex::MAILBOX_2 => {
                let tsr = core::ptr::read_volatile(&raw mut (*bxcan).control.tsr);
                (tsr & (1 << 17)) != 0
            }
        }
    }
}

fn bxCan_tx_status_shift(mailbox_index: BxCanTxMailboxIndex) -> u32 {
    (mailbox_index as u32) * 8
}

pub fn bxCan_get_transmit_status(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
) -> BxCanTransmitStatus {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    let shift = bxCan_tx_status_shift(mailbox_index);
    let tsr = unsafe { core::ptr::read_volatile(&raw const (*bxcan).control.tsr) };

    if tsr & (1 << shift) == 0 {
        return BxCanTransmitStatus::PENDING;
    }
    if tsr & (1 << (shift + 1)) != 0 {
        return BxCanTransmitStatus::SUCCESS;
    }
    if tsr & (1 << (shift + 2)) != 0 {
        return BxCanTransmitStatus::ARBITRATION_LOST;
    }
    BxCanTransmitStatus::TRANSMIT_ERROR
}
pub fn bxCan_abort_transmission(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
) {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    match mailbox_index {
        BxCanTxMailboxIndex::MAILBOX_0 => {
            let abort = 1 << 7;
            unsafe {
                core::ptr::write_volatile(&raw mut (*bxcan).control.tsr, abort);
            }
        }
        BxCanTxMailboxIndex::MAILBOX_1 => {
            let abort = 1 << 15;
            unsafe {
                core::ptr::write_volatile(&raw mut (*bxcan).control.tsr, abort);
            }
        }
        BxCanTxMailboxIndex::MAILBOX_2 => {
            let abort = 1 << 23;
            unsafe {
                core::ptr::write_volatile(&raw mut (*bxcan).control.tsr, abort);
            }
        }
    }
}
pub fn bxCan_clear_transmit_status(
    bxcan_number: BxCanControllerNumberType,
    mailbox_index: BxCanTxMailboxIndex,
) {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    let request_complete = 1 << bxCan_tx_status_shift(mailbox_index);
    unsafe {
        // RQCPx is cleared by writing one. TXOKx/ALSTx/TERRx are cleared with it.
        core::ptr::write_volatile(&raw mut (*bxcan).control.tsr, request_complete);
    }
}

pub fn bxCan_get_rx_pending_count(
    bxcan_number: BxCanControllerNumberType,
    fifo_index: BxCanRxFifoIndex,
) -> u8 {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    let fifo_register = unsafe {
        match fifo_index {
            BxCanRxFifoIndex::FIFO_0 => &raw const (*bxcan).control.rf0r,
            BxCanRxFifoIndex::FIFO_1 => &raw const (*bxcan).control.rf1r,
        }
    };
    (unsafe { core::ptr::read_volatile(fifo_register) } & 0x03) as u8
}

pub fn bxCan_read_rx_fifo(
    bxcan_number: BxCanControllerNumberType,
    fifo_index: BxCanRxFifoIndex,
) -> Option<BxCanRxFrame> {
    if bxCan_get_rx_pending_count(bxcan_number, fifo_index) == 0 {
        return None;
    }

    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    let rx_index = fifo_index as usize;
    let rir = unsafe { core::ptr::read_volatile(&raw const (*bxcan).rx[rx_index].rir) };
    let rdtr = unsafe { core::ptr::read_volatile(&raw const (*bxcan).rx[rx_index].rdtr) };
    let rdlr = unsafe { core::ptr::read_volatile(&raw const (*bxcan).rx[rx_index].rdlr) };
    let rdhr = unsafe { core::ptr::read_volatile(&raw const (*bxcan).rx[rx_index].rdhr) };
    let is_extended_id = rir & (1 << 2) != 0;
    let id = if is_extended_id {
        (rir >> 3) & 0x1FFF_FFFF
    } else {
        (rir >> 21) & 0x7FF
    };
    let filter_match_index = ((rdtr >> 8) & 0xFF) as u8;
    let raw_dlc = (rdtr & 0x0F) as u8;
    let dlc = if raw_dlc > 8 { 8 } else { raw_dlc };
    Some(BxCanRxFrame {
        rx_frame: BxCanFrame {
            id,
            is_extended_id,
            is_remote_frame: rir & (1 << 1) != 0,
            // Classical CAN reserves DLC values 9..15 but they still describe
            // an eight-byte payload. Never expose a length beyond `data`.
            dlc,
            data: [
                rdlr as u8,
                (rdlr >> 8) as u8,
                (rdlr >> 16) as u8,
                (rdlr >> 24) as u8,
                rdhr as u8,
                (rdhr >> 8) as u8,
                (rdhr >> 16) as u8,
                (rdhr >> 24) as u8,
            ],
        },
        filter_match_index,
    })
}

pub fn bxCan_release_rx_fifo(
    bxcan_number: BxCanControllerNumberType,
    fifo_index: BxCanRxFifoIndex,
) {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    unsafe {
        match fifo_index {
            BxCanRxFifoIndex::FIFO_0 => {
                core::ptr::write_volatile(&raw mut (*bxcan).control.rf0r, 1 << 5)
            }
            BxCanRxFifoIndex::FIFO_1 => {
                core::ptr::write_volatile(&raw mut (*bxcan).control.rf1r, 1 << 5)
            }
        }
    }
}

pub fn bxCan_clear_rx_fifo_status(
    bxcan_number: BxCanControllerNumberType,
    fifo_index: BxCanRxFifoIndex,
) {
    let bxcan = bxCan_get_controller_baseaddr(bxcan_number);
    let clear_full_and_overrun = (1 << 3) | (1 << 4);
    unsafe {
        match fifo_index {
            BxCanRxFifoIndex::FIFO_0 => {
                core::ptr::write_volatile(&raw mut (*bxcan).control.rf0r, clear_full_and_overrun)
            }
            BxCanRxFifoIndex::FIFO_1 => {
                core::ptr::write_volatile(&raw mut (*bxcan).control.rf1r, clear_full_and_overrun)
            }
        }
    }
}
