// Test name:
//     STM32F407 bxCAN MCAL API silent-loopback test
//
// Coverage:
//     - Can_Init null/success/duplicate-call behavior
//     - Controller state validation and START/STOP/SLEEP transitions
//     - Can_Write validation, three-mailbox allocation, and CAN_BUSY
//     - TX shadow state (HTH, mailbox, and swPduHandle)
//     - Polling TX confirmation, mailbox reuse, STOP cleanup, and TX abort
//     - FIFO reception and FMI-to-HRH resolution
//
// Expected debugger result:
//     CAN_MCAL_TEST_RESULT = 1 (Passed)

// Hardware prerequisite:
//     PB8 -> CAN1_RX, AF9, pull-up enabled
//     PB9 -> CAN1_TX, AF9

// Silent loopback does not require an external CAN transceiver.

use crate::bsw::common_type::PduInfoType;
use crate::mcal::can::can::{
    Can_GetControllerState, Can_GetDriverInitializationStatus, Can_Init, Can_SetControllerMode,
};
use crate::mcal::can::can_rx::{
    Can_MainFunction_Read, Can_RegisterRxIndication, Can_ResolveHrhFromFilterMatchIndex,
};
use crate::mcal::can::can_tx::{Can_MainFunction_Write, Can_Write};
use crate::mcal::can::can_type::{
    Can_ControllerStateType, Can_HwType, Can_PduType, Can_ReturnType,
};
use crate::mcal::cfg::can_cfg::{CAN_CONFIG, CAN_TX_HW_OBJECTS};
use crate::register::bxcan::{
    bxCan_get_rx_pending_count, bxCan_get_transmit_status, bxCan_is_initialization_acknowledged,
    bxCan_is_sleep_acknowledged, bxCan_is_transmit_completed, bxCan_is_transmit_requested,
    bxCan_set_debug_mode,
};
use crate::register::bxcan_type::{
    BxCanControllerNumberType, BxCanDebugMode, BxCanRxFifoIndex, BxCanTransmitStatus,
    BxCanTxMailboxIndex,
};
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

const CAN_TEST_TIMEOUT: u32 = 100_000;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanMcalTestResult {
    NotRun = 0,
    Passed,
    PreInitStateFailed,
    PreInitWriteFailed,
    NullInitFailed,
    InitializationFailed,
    InitialControllerStateFailed,
    InvalidControllerAccepted,
    StartTransitionFailed,
    InvalidTransitionAccepted,
    NullPduAccepted,
    InvalidHthAccepted,
    ReceiveHohAccepted,
    InvalidDlcAccepted,
    InvalidIdAccepted,
    FailedWriteRuntimeCorrupted,
    ValidWriteFailed,
    TxRuntimeMismatch,
    MailboxCapacityFailed,
    TransmitTimeout,
    TransmitFailed,
    MainFunctionWriteFailed,
    PostConfirmationWriteFailed,
    ReceiveTimeout,
    ReceiveMismatch,
    StopTransitionFailed,
    StopCleanupFailed,
    AbortCleanupFailed,
    SleepTransitionFailed,
    WakeupTransitionFailed,
}

pub static CAN_MCAL_TEST_RESULT: AtomicU8 = AtomicU8::new(CanMcalTestResult::NotRun as u8);
static CAN_RX_INDICATION_COUNT: AtomicU8 = AtomicU8::new(0);
static CAN_RX_INDICATION_VALID: AtomicBool = AtomicBool::new(true);

const CAN_TX_PDUS: [Can_PduType; 3] = [
    Can_PduType {
        swPduHandle: 10,
        length: 2,
        id: 0x120,
        sdu: [0x10, 0x11, 0, 0, 0, 0, 0, 0],
    },
    Can_PduType {
        swPduHandle: 11,
        length: 2,
        id: 0x121,
        sdu: [0x20, 0x21, 0, 0, 0, 0, 0, 0],
    },
    Can_PduType {
        swPduHandle: 12,
        length: 2,
        id: 0x122,
        sdu: [0x30, 0x31, 0, 0, 0, 0, 0, 0],
    },
];

fn can_rx_indication(mailbox: &Can_HwType, pdu: &PduInfoType) {
    let index = CAN_RX_INDICATION_COUNT.fetch_add(1, Ordering::SeqCst) as usize;
    if index >= CAN_TX_PDUS.len() || pdu.data.is_null() {
        CAN_RX_INDICATION_VALID.store(false, Ordering::SeqCst);
        return;
    }
    let expected = &CAN_TX_PDUS[index];
    let data = unsafe { core::slice::from_raw_parts(pdu.data, pdu.length as usize) };
    if mailbox.CanId != expected.id
        || mailbox.Hoh != 0
        || mailbox.ControllerId != 0
        || pdu.length != expected.length as u32
        || data != &expected.sdu[..expected.length as usize]
    {
        CAN_RX_INDICATION_VALID.store(false, Ordering::SeqCst);
    }
}

fn stop_with_result(result: CanMcalTestResult) -> ! {
    CAN_MCAL_TEST_RESULT.store(result as u8, Ordering::SeqCst);
    loop {
        core::hint::black_box(CAN_MCAL_TEST_RESULT.load(Ordering::SeqCst));
    }
}

fn mailbox_from_index(index: usize) -> BxCanTxMailboxIndex {
    match index {
        0 => BxCanTxMailboxIndex::MAILBOX_0,
        1 => BxCanTxMailboxIndex::MAILBOX_1,
        _ => BxCanTxMailboxIndex::MAILBOX_2,
    }
}

pub fn run() -> ! {
    CAN_MCAL_TEST_RESULT.store(CanMcalTestResult::NotRun as u8, Ordering::SeqCst);

    let pre_init_pdu = Can_PduType {
        swPduHandle: 1,
        length: 1,
        id: 0x100,
        sdu: [0x11, 0, 0, 0, 0, 0, 0, 0],
    };
    if Can_GetControllerState(0) != Can_ControllerStateType::CAN_CS_UNINIT
        || Can_GetControllerState(2) != Can_ControllerStateType::CAN_CS_UNINIT
    {
        stop_with_result(CanMcalTestResult::PreInitStateFailed);
    }
    if Can_Write(1, &pre_init_pdu) != Can_ReturnType::CAN_NOT_OK {
        stop_with_result(CanMcalTestResult::PreInitWriteFailed);
    }

    Can_Init(core::ptr::null());
    if Can_GetDriverInitializationStatus() {
        stop_with_result(CanMcalTestResult::NullInitFailed);
    }

    Can_Init(&CAN_CONFIG);
    if !Can_GetDriverInitializationStatus() {
        stop_with_result(CanMcalTestResult::InitializationFailed);
    }
    if Can_GetControllerState(0) != Can_ControllerStateType::CAN_CS_STOPPED
        || Can_GetControllerState(1) != Can_ControllerStateType::CAN_CS_STOPPED
        || !bxCan_is_initialization_acknowledged(BxCanControllerNumberType::BxCan1)
        || !bxCan_is_initialization_acknowledged(BxCanControllerNumberType::BxCan2)
    {
        stop_with_result(CanMcalTestResult::InitialControllerStateFailed);
    }

    // A second initialization call must leave the active configuration intact.
    Can_Init(&CAN_CONFIG);
    if !Can_GetDriverInitializationStatus()
        || Can_GetControllerState(0) != Can_ControllerStateType::CAN_CS_STOPPED
    {
        stop_with_result(CanMcalTestResult::InitializationFailed);
    }

    bxCan_set_debug_mode(
        BxCanControllerNumberType::BxCan1,
        BxCanDebugMode::SILENT_LOOPBACK,
    );
    if Can_SetControllerMode(2, Can_ControllerStateType::CAN_CS_STARTED)
        != Can_ReturnType::CAN_NOT_OK
    {
        stop_with_result(CanMcalTestResult::InvalidControllerAccepted);
    }
    if Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_STARTED) != Can_ReturnType::CAN_OK
        || Can_GetControllerState(0) != Can_ControllerStateType::CAN_CS_STARTED
        || bxCan_is_initialization_acknowledged(BxCanControllerNumberType::BxCan1)
    {
        stop_with_result(CanMcalTestResult::StartTransitionFailed);
    }
    if Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_STARTED)
        != Can_ReturnType::CAN_NOT_OK
        || Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_SLEEP)
            != Can_ReturnType::CAN_NOT_OK
    {
        stop_with_result(CanMcalTestResult::InvalidTransitionAccepted);
    }

    if Can_Write(1, core::ptr::null()) != Can_ReturnType::CAN_NOT_OK {
        stop_with_result(CanMcalTestResult::NullPduAccepted);
    }
    if Can_Write(0xFF, &pre_init_pdu) != Can_ReturnType::CAN_NOT_OK {
        stop_with_result(CanMcalTestResult::InvalidHthAccepted);
    }
    if Can_Write(0, &pre_init_pdu) != Can_ReturnType::CAN_NOT_OK {
        stop_with_result(CanMcalTestResult::ReceiveHohAccepted);
    }

    let invalid_dlc_pdu = Can_PduType {
        swPduHandle: 2,
        length: 9,
        id: 0x101,
        sdu: [0; 8],
    };
    if Can_Write(1, &invalid_dlc_pdu) != Can_ReturnType::CAN_NOT_OK {
        stop_with_result(CanMcalTestResult::InvalidDlcAccepted);
    }
    let invalid_id_pdu = Can_PduType {
        swPduHandle: 3,
        length: 1,
        id: 0x800,
        sdu: [0; 8],
    };
    if Can_Write(1, &invalid_id_pdu) != Can_ReturnType::CAN_NOT_OK {
        stop_with_result(CanMcalTestResult::InvalidIdAccepted);
    }
    let mut mailbox_index: usize = 0;
    while mailbox_index < 3 {
        if unsafe { CAN_TX_HW_OBJECTS[mailbox_index].is_busy } {
            stop_with_result(CanMcalTestResult::FailedWriteRuntimeCorrupted);
        }
        mailbox_index += 1;
    }

    mailbox_index = 0;
    while mailbox_index < 3 {
        if Can_Write(1, &CAN_TX_PDUS[mailbox_index]) != Can_ReturnType::CAN_OK {
            stop_with_result(CanMcalTestResult::ValidWriteFailed);
        }
        let tx_status = unsafe { CAN_TX_HW_OBJECTS[mailbox_index] };
        if !tx_status.is_busy
            || tx_status.mailbox_index as usize != mailbox_index
            || tx_status.hth != 1
            || tx_status.sw_pdu_handle != CAN_TX_PDUS[mailbox_index].swPduHandle
            || tx_status.transmission_status != Can_ReturnType::CAN_NOT_OK
        {
            stop_with_result(CanMcalTestResult::TxRuntimeMismatch);
        }
        mailbox_index += 1;
    }

    if Can_Write(1, &pre_init_pdu) != Can_ReturnType::CAN_BUSY {
        stop_with_result(CanMcalTestResult::MailboxCapacityFailed);
    }

    mailbox_index = 0;
    while mailbox_index < 3 {
        let mailbox = mailbox_from_index(mailbox_index);
        let mut timeout = CAN_TEST_TIMEOUT;
        loop {
            let tx_status = bxCan_get_transmit_status(BxCanControllerNumberType::BxCan1, mailbox);
            if tx_status == BxCanTransmitStatus::SUCCESS {
                break;
            }
            if tx_status != BxCanTransmitStatus::PENDING {
                stop_with_result(CanMcalTestResult::TransmitFailed);
            }
            if timeout == 0 {
                stop_with_result(CanMcalTestResult::TransmitTimeout);
            }
            timeout -= 1;
            core::hint::spin_loop();
        }
        mailbox_index += 1;
    }

    Can_MainFunction_Write();
    mailbox_index = 0;
    while mailbox_index < 3 {
        let tx_status = unsafe { CAN_TX_HW_OBJECTS[mailbox_index] };
        if tx_status.is_busy || tx_status.transmission_status != Can_ReturnType::CAN_OK {
            stop_with_result(CanMcalTestResult::MainFunctionWriteFailed);
        }
        mailbox_index += 1;
    }

    let mut timeout = CAN_TEST_TIMEOUT;
    while bxCan_get_rx_pending_count(BxCanControllerNumberType::BxCan1, BxCanRxFifoIndex::FIFO_0)
        < 3
    {
        if timeout == 0 {
            stop_with_result(CanMcalTestResult::ReceiveTimeout);
        }
        timeout -= 1;
        core::hint::spin_loop();
    }

    if Can_ResolveHrhFromFilterMatchIndex(&CAN_CONFIG, 0, 0) != Some(0) {
        stop_with_result(CanMcalTestResult::ReceiveMismatch);
    }
    CAN_RX_INDICATION_COUNT.store(0, Ordering::SeqCst);
    CAN_RX_INDICATION_VALID.store(true, Ordering::SeqCst);
    Can_RegisterRxIndication(Some(can_rx_indication));
    Can_MainFunction_Read();
    Can_RegisterRxIndication(None);
    if CAN_RX_INDICATION_COUNT.load(Ordering::SeqCst) != CAN_TX_PDUS.len() as u8
        || !CAN_RX_INDICATION_VALID.load(Ordering::SeqCst)
        || bxCan_get_rx_pending_count(BxCanControllerNumberType::BxCan1, BxCanRxFifoIndex::FIFO_0)
            != 0
    {
        stop_with_result(CanMcalTestResult::ReceiveMismatch);
    }

    // A mailbox released by Can_MainFunction_Write must be reusable. Keep its
    // loopback frame pending so STOP has to drain FIFO0 itself.
    if Can_Write(1, &pre_init_pdu) != Can_ReturnType::CAN_OK {
        stop_with_result(CanMcalTestResult::PostConfirmationWriteFailed);
    }
    let mut timeout = CAN_TEST_TIMEOUT;
    loop {
        let tx_status = bxCan_get_transmit_status(
            BxCanControllerNumberType::BxCan1,
            BxCanTxMailboxIndex::MAILBOX_0,
        );
        if tx_status == BxCanTransmitStatus::SUCCESS {
            break;
        }
        if tx_status != BxCanTransmitStatus::PENDING {
            stop_with_result(CanMcalTestResult::TransmitFailed);
        }
        if timeout == 0 {
            stop_with_result(CanMcalTestResult::TransmitTimeout);
        }
        timeout -= 1;
        core::hint::spin_loop();
    }
    timeout = CAN_TEST_TIMEOUT;
    while bxCan_get_rx_pending_count(BxCanControllerNumberType::BxCan1, BxCanRxFifoIndex::FIFO_0)
        == 0
    {
        if timeout == 0 {
            stop_with_result(CanMcalTestResult::ReceiveTimeout);
        }
        timeout -= 1;
        core::hint::spin_loop();
    }

    if Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_STOPPED) != Can_ReturnType::CAN_OK
        || Can_GetControllerState(0) != Can_ControllerStateType::CAN_CS_STOPPED
        || !bxCan_is_initialization_acknowledged(BxCanControllerNumberType::BxCan1)
    {
        stop_with_result(CanMcalTestResult::StopTransitionFailed);
    }
    if bxCan_get_rx_pending_count(BxCanControllerNumberType::BxCan1, BxCanRxFifoIndex::FIFO_0) != 0
        || bxCan_get_rx_pending_count(BxCanControllerNumberType::BxCan1, BxCanRxFifoIndex::FIFO_1)
            != 0
        || bxCan_is_transmit_completed(
            BxCanControllerNumberType::BxCan1,
            BxCanTxMailboxIndex::MAILBOX_0,
        )
        || unsafe { CAN_TX_HW_OBJECTS[0].is_busy }
    {
        stop_with_result(CanMcalTestResult::StopCleanupFailed);
    }

    // Normal mode without a transceiver cannot receive an ACK, so TX remains
    // pending. STOP must abort it and clear the shadow state.
    bxCan_set_debug_mode(BxCanControllerNumberType::BxCan1, BxCanDebugMode::NORMAL);
    if Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_STARTED) != Can_ReturnType::CAN_OK
        || Can_Write(1, &pre_init_pdu) != Can_ReturnType::CAN_OK
        || !bxCan_is_transmit_requested(
            BxCanControllerNumberType::BxCan1,
            BxCanTxMailboxIndex::MAILBOX_0,
        )
        || Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_STOPPED)
            != Can_ReturnType::CAN_OK
        || bxCan_is_transmit_requested(
            BxCanControllerNumberType::BxCan1,
            BxCanTxMailboxIndex::MAILBOX_0,
        )
        || unsafe { CAN_TX_HW_OBJECTS[0].is_busy }
    {
        stop_with_result(CanMcalTestResult::AbortCleanupFailed);
    }
    if Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_SLEEP) != Can_ReturnType::CAN_OK
        || Can_GetControllerState(0) != Can_ControllerStateType::CAN_CS_SLEEP
        || !bxCan_is_sleep_acknowledged(BxCanControllerNumberType::BxCan1)
    {
        stop_with_result(CanMcalTestResult::SleepTransitionFailed);
    }
    if Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_STARTED)
        != Can_ReturnType::CAN_NOT_OK
    {
        stop_with_result(CanMcalTestResult::InvalidTransitionAccepted);
    }
    if Can_SetControllerMode(0, Can_ControllerStateType::CAN_CS_STOPPED) != Can_ReturnType::CAN_OK
        || Can_GetControllerState(0) != Can_ControllerStateType::CAN_CS_STOPPED
        || !bxCan_is_initialization_acknowledged(BxCanControllerNumberType::BxCan1)
    {
        stop_with_result(CanMcalTestResult::WakeupTransitionFailed);
    }

    stop_with_result(CanMcalTestResult::Passed)
}
