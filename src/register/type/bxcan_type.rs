#![allow(dead_code)]
#![allow(non_camel_case_types)]
//! Register layout for the STM32F407 dual bxCAN peripheral.
//!
//! All accesses through these structures must use volatile reads and writes.
//! CAN1 owns the shared filter block used by both CAN controllers.

pub const BXCAN1_BASE_ADDRESS: usize = 0x4000_6400;
pub const BXCAN2_BASE_ADDRESS: usize = 0x4000_6800;
pub const BXCAN_FILTER_OFFSET: usize = 0x0200;
pub const BXCAN_FILTER_BASE_ADDRESS: usize = BXCAN1_BASE_ADDRESS + BXCAN_FILTER_OFFSET;
pub const BXCAN_FILTER_BANK_COUNT: u8 = 28;

/// Common control/status registers at controller offset `0x000..0x020`.
#[repr(C)]
pub struct BxCanControlRegisters {
    pub mcr: u32,  // 0x00 Master control register
    pub msr: u32,  // 0x04 Master status register
    pub tsr: u32,  // 0x08 Transmit status register
    pub rf0r: u32, // 0x0C Receive FIFO 0 register
    pub rf1r: u32, // 0x10 Receive FIFO 1 register
    pub ier: u32,  // 0x14 Interrupt enable register
    pub esr: u32,  // 0x18 Error status register
    pub btr: u32,  // 0x1C Bit timing register
}

/// One transmit mailbox. Three instances start at controller offset `0x180`.
#[repr(C)]
pub struct BxCanTxMailboxRegisters {
    pub tir: u32,  // +0x00 Identifier register
    pub tdtr: u32, // +0x04 Data length and time stamp register
    pub tdlr: u32, // +0x08 Data low register
    pub tdhr: u32, // +0x0C Data high register
}

/// One receive FIFO mailbox. Two instances start at controller offset `0x1B0`.
#[repr(C)]
pub struct BxCanRxMailboxRegisters {
    pub rir: u32,  // +0x00 Identifier register
    pub rdtr: u32, // +0x04 Data length and time stamp register
    pub rdlr: u32, // +0x08 Data low register
    pub rdhr: u32, // +0x0C Data high register
}

/// Controller-local registers shared by CAN1 and CAN2.
///
/// This structure stops at offset `0x1D0`. CAN2 does not own a filter block;
/// both controllers use the filter block owned by CAN1.
#[repr(C)]
pub struct BxCanControllerRegisters {
    pub control: BxCanControlRegisters,   // 0x000
    _reserved_020_17f: [u32; 88],         // 0x020..0x180
    pub tx: [BxCanTxMailboxRegisters; 3], // 0x180..0x1B0
    pub rx: [BxCanRxMailboxRegisters; 2], // 0x1B0..0x1D0
}

/// One of the 28 shared acceptance-filter banks.
#[repr(C)]
pub struct BxCanFilterBankRegisters {
    pub fr1: u32, // +0x00 Filter bank register 1
    pub fr2: u32, // +0x04 Filter bank register 2
}

/// Shared filter registers beginning at CAN1 offset `0x200`.
#[repr(C)]
pub struct BxCanFilterRegisters {
    pub fmr: u32,       // +0x00 (absolute CAN1 offset 0x200)
    pub fm1r: u32,      // +0x04 (absolute CAN1 offset 0x204)
    _reserved_008: u32, // +0x08
    pub fs1r: u32,      // +0x0C (absolute CAN1 offset 0x20C)
    _reserved_010: u32, // +0x10
    pub ffa1r: u32,     // +0x14 (absolute CAN1 offset 0x214)
    _reserved_018: u32, // +0x18
    pub fa1r: u32,      // +0x1C (absolute CAN1 offset 0x21C)
    _reserved_020_03f: [u32; 8],
    pub banks: [BxCanFilterBankRegisters; 28], // +0x40 (absolute 0x240)
}

/// Complete CAN1 map, including the filter block shared with CAN2.
#[repr(C)]
pub struct BxCan1RegisterBlock {
    pub controller: BxCanControllerRegisters, // 0x000..0x1D0
    _reserved_1d0_1ff: [u32; 12],             // 0x1D0..0x200
    pub filters: BxCanFilterRegisters,        // 0x200..0x320
}

// Keep the hand-written register map checked by the compiler. A misplaced
// reserved field would otherwise redirect volatile accesses to another CAN
// register while still compiling successfully.
const _: () = {
    assert!(core::mem::size_of::<BxCanControlRegisters>() == 0x20);
    assert!(core::mem::size_of::<BxCanTxMailboxRegisters>() == 0x10);
    assert!(core::mem::size_of::<BxCanRxMailboxRegisters>() == 0x10);
    assert!(core::mem::offset_of!(BxCanControllerRegisters, tx) == 0x180);
    assert!(core::mem::offset_of!(BxCanControllerRegisters, rx) == 0x1B0);
    assert!(core::mem::size_of::<BxCanControllerRegisters>() == 0x1D0);
    assert!(core::mem::offset_of!(BxCanFilterRegisters, banks) == 0x40);
    assert!(core::mem::size_of::<BxCanFilterRegisters>() == 0x120);
    assert!(core::mem::offset_of!(BxCan1RegisterBlock, filters) == 0x200);
    assert!(core::mem::size_of::<BxCan1RegisterBlock>() == 0x320);
};

#[inline(always)]
pub const fn bxcan1_registers_no_filter() -> *mut BxCanControllerRegisters {
    BXCAN1_BASE_ADDRESS as *mut BxCanControllerRegisters
}
#[inline(always)]
pub const fn bxcan1_registers_with_filter() -> *mut BxCan1RegisterBlock {
    BXCAN1_BASE_ADDRESS as *mut BxCan1RegisterBlock
}
#[inline(always)]
pub const fn bxcan2_registers() -> *mut BxCanControllerRegisters {
    BXCAN2_BASE_ADDRESS as *mut BxCanControllerRegisters
}

#[inline(always)]
pub const fn bxcan_filter_registers() -> *mut BxCanFilterRegisters {
    BXCAN_FILTER_BASE_ADDRESS as *mut BxCanFilterRegisters
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanControllerNumberType {
    BxCan1,
    BxCan2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanOperationMode {
    INITIALIZATION,
    NORMAL,
    SLEEP,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanDebugMode {
    NORMAL,
    SILENT,
    LOOPBACK,
    SILENT_LOOPBACK,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BxCanBitTiming {
    pub prescaler: u16,
    pub time_segment_1: u8,
    pub time_segment_2: u8,
    pub sync_jump_width: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanFilterMode {
    MASK,
    LIST,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanFilterScale {
    SCALE_16_BIT,
    SCALE_32_BIT,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanFilterFifo {
    FIFO0,
    FIFO1,
}

#[repr(usize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanTxMailboxIndex {
    MAILBOX_0,
    MAILBOX_1,
    MAILBOX_2,
}

#[repr(usize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanRxFifoIndex {
    FIFO_0,
    FIFO_1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BxCanTransmitStatus {
    PENDING,
    SUCCESS,
    ARBITRATION_LOST,
    TRANSMIT_ERROR,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BxCanFrame {
    pub id: u32,
    pub is_extended_id: bool,
    pub is_remote_frame: bool,
    pub dlc: u8,
    pub data: [u8; 8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BxCanRxFrame {
    pub rx_frame: BxCanFrame,
    pub filter_match_index: u8,
}
