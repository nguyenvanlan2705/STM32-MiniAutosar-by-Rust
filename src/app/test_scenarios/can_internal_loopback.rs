// Test name:
//     STM32F407 bxCAN1 silent internal loopback
//
// Description:
//     Initializes native bxCAN1, transmits one standard data frame through a
//     TX mailbox, receives it through FIFO0, and compares ID, DLC, and payload.
//     No external CAN transceiver or CAN bus wiring is required.
//
// Hardware prerequisite:
//     PB8  -> CAN1_RX, AF9, pull-up enabled
//     PB9  -> CAN1_TX, AF9
//
// Expected debugger result:
//     BXCAN1_LOOPBACK_TEST_RESULT = 1 (Passed)
//     BXCAN1_TEST_MCR_SNAPSHOT and BXCAN1_TEST_MSR_SNAPSHOT retain the final
//     controller state for diagnosis.

use crate::mcal::can::can_rx::Can_ResolveHrhFromFilterMatchIndex;
use crate::mcal::cfg::can_cfg::CAN_CONFIG;
use crate::register::bxcan::*;
use crate::register::bxcan_type::*;
use core::sync::atomic::{AtomicU8, AtomicU32, Ordering};

const BXCAN_TEST_TIMEOUT: u32 = 100_000;
const BXCAN_TEST_ID: u32 = 0x123;
const BXCAN_TEST_DATA: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanLoopbackTestResult {
    NotRun = 0,
    Passed,
    InitEntryTimeout,
    InvalidBitTiming,
    FilterConfigurationFailed,
    InitExitTimeout,
    NoEmptyTxMailbox,
    InvalidTxHeader,
    InvalidDlc,
    TransmitTimeout,
    TransmitFailed,
    ReceiveTimeout,
    ReceiveMismatch,
}

pub static BXCAN1_LOOPBACK_TEST_RESULT: AtomicU8 =
    AtomicU8::new(CanLoopbackTestResult::NotRun as u8);
pub static BXCAN1_TEST_MCR_SNAPSHOT: AtomicU32 = AtomicU32::new(0);
pub static BXCAN1_TEST_MSR_SNAPSHOT: AtomicU32 = AtomicU32::new(0);

fn capture_controller_state() {
    BXCAN1_TEST_MCR_SNAPSHOT.store(
        bxCan_read_master_control(BxCanControllerNumberType::BxCan1),
        Ordering::SeqCst,
    );
    BXCAN1_TEST_MSR_SNAPSHOT.store(
        bxCan_read_master_status(BxCanControllerNumberType::BxCan1),
        Ordering::SeqCst,
    );
}

fn set_test_result(result: CanLoopbackTestResult) -> CanLoopbackTestResult {
    capture_controller_state();
    BXCAN1_LOOPBACK_TEST_RESULT.store(result as u8, Ordering::SeqCst);
    result
}

fn initialize_bxcan1() -> bool {
    bxCan_enable_peripheral_clock(BxCanControllerNumberType::BxCan1);
    bxCan_reset_peripheral(BxCanControllerNumberType::BxCan1);

    if !bxCan_enter_initialization(BxCanControllerNumberType::BxCan1, BXCAN_TEST_TIMEOUT) {
        set_test_result(CanLoopbackTestResult::InitEntryTimeout);
        return false;
    }

    // PCLK1 = 16 MHz, BRP = 2, 16 TQ/bit -> 500 kbit/s, SP = 87.5%.
    let bit_timing = BxCanBitTiming {
        prescaler: 2,
        time_segment_1: 13,
        time_segment_2: 2,
        sync_jump_width: 1,
    };
    if !bxCan_set_baudrate(BxCanControllerNumberType::BxCan1, bit_timing) {
        set_test_result(CanLoopbackTestResult::InvalidBitTiming);
        return false;
    }
    bxCan_set_debug_mode(
        BxCanControllerNumberType::BxCan1,
        BxCanDebugMode::SILENT_LOOPBACK,
    );

    // Bank 0 accepts every frame and routes it to FIFO0.
    bxCan_filter_enter_initialization();
    let filter_configured = bxCan_filter_set_can2_start_bank(14)
        && bxCan_filter_set_bank_active(0, false)
        && bxCan_filter_set_bank_mode(0, BxCanFilterMode::MASK)
        && bxCan_filter_set_bank_scale(0, BxCanFilterScale::SCALE_32_BIT)
        && bxCan_filter_set_bank_fifo(0, BxCanFilterFifo::FIFO0)
        && bxCan_filter_write_bank(0, 0, 0)
        && bxCan_filter_set_bank_active(0, true);
    bxCan_filter_leave_initialization();

    if !filter_configured {
        set_test_result(CanLoopbackTestResult::FilterConfigurationFailed);
        return false;
    }
    if !bxCan_exit_initialization(BxCanControllerNumberType::BxCan1, BXCAN_TEST_TIMEOUT) {
        set_test_result(CanLoopbackTestResult::InitExitTimeout);
        return false;
    }

    true
}

fn transmit_and_verify() -> CanLoopbackTestResult {
    let mailbox = match bxCan_check_empty_tx_mailbox(BxCanControllerNumberType::BxCan1) {
        Some(mailbox) => mailbox,
        None => return set_test_result(CanLoopbackTestResult::NoEmptyTxMailbox),
    };

    bxCan_clear_transmit_status(BxCanControllerNumberType::BxCan1, mailbox);
    if !bxCan_write_header(
        BxCanControllerNumberType::BxCan1,
        mailbox,
        BXCAN_TEST_ID,
        false,
        false,
    ) {
        return set_test_result(CanLoopbackTestResult::InvalidTxHeader);
    }
    if !bxCan_write_data_length_code(BxCanControllerNumberType::BxCan1, mailbox, 8) {
        return set_test_result(CanLoopbackTestResult::InvalidDlc);
    }
    bxCan_write_data(BxCanControllerNumberType::BxCan1, mailbox, &BXCAN_TEST_DATA);
    bxCan_request_transmission(BxCanControllerNumberType::BxCan1, mailbox);

    let mut timeout = BXCAN_TEST_TIMEOUT;
    loop {
        let status = bxCan_get_transmit_status(BxCanControllerNumberType::BxCan1, mailbox);
        if status == BxCanTransmitStatus::SUCCESS {
            break;
        }
        if status != BxCanTransmitStatus::PENDING {
            return set_test_result(CanLoopbackTestResult::TransmitFailed);
        }
        if timeout == 0 {
            return set_test_result(CanLoopbackTestResult::TransmitTimeout);
        }
        timeout -= 1;
        core::hint::spin_loop();
    }

    timeout = BXCAN_TEST_TIMEOUT;
    while bxCan_get_rx_pending_count(BxCanControllerNumberType::BxCan1, BxCanRxFifoIndex::FIFO_0)
        == 0
    {
        if timeout == 0 {
            return set_test_result(CanLoopbackTestResult::ReceiveTimeout);
        }
        timeout -= 1;
        core::hint::spin_loop();
    }

    let received_frame =
        bxCan_read_rx_fifo(BxCanControllerNumberType::BxCan1, BxCanRxFifoIndex::FIFO_0);
    bxCan_release_rx_fifo(BxCanControllerNumberType::BxCan1, BxCanRxFifoIndex::FIFO_0);

    match received_frame {
        Some(frame)
            if frame.rx_frame.id == BXCAN_TEST_ID
                && !frame.rx_frame.is_extended_id
                && !frame.rx_frame.is_remote_frame
                && frame.rx_frame.dlc == 8
                && frame.rx_frame.data == BXCAN_TEST_DATA
                && frame.filter_match_index == 0
                && Can_ResolveHrhFromFilterMatchIndex(&CAN_CONFIG, 0, frame.filter_match_index)
                    == Some(0) =>
        {
            set_test_result(CanLoopbackTestResult::Passed)
        }
        _ => set_test_result(CanLoopbackTestResult::ReceiveMismatch),
    }
}

pub fn run() -> ! {
    BXCAN1_LOOPBACK_TEST_RESULT.store(CanLoopbackTestResult::NotRun as u8, Ordering::SeqCst);

    if initialize_bxcan1() {
        let _ = transmit_and_verify();
    }

    loop {
        core::hint::black_box(BXCAN1_LOOPBACK_TEST_RESULT.load(Ordering::SeqCst));
        core::hint::black_box(BXCAN1_TEST_MCR_SNAPSHOT.load(Ordering::SeqCst));
        core::hint::black_box(BXCAN1_TEST_MSR_SNAPSHOT.load(Ordering::SeqCst));
    }
}
