// Test name:
//     SPI cancel queued sequence
//
// Description:
//     Verifies the Spi_Cancel() path for a sequence that has been queued by
//     Spi_ASyncTransmit() but has not yet been activated by Spi_MainFunction_Handling().
//     This is the safest cancel checkpoint because no byte transfer or CS transaction
//     has started yet.
//
// Input/setup:
//     Sequence: SPI_SEQUENCE_2
//     Job: SPI_JOB_1 on SPI2
//     Channels:
//         SPI2_CHANNEL_CMD  -> TX [0x03], length 1
//         SPI2_CHANNEL_ADDR -> TX [0x0f], length 1
//         SPI2_CHANNEL_DATA -> TX [0xaa, 0x55, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc], length 8
//
// Expected output:
//     Spi_ASyncTransmit(SPI_SEQUENCE_2) returns SPI_E_OK.
//     Spi_Cancel(SPI_SEQUENCE_2) returns SPI_E_OK.
//     sequence_result reaches SPI_SEQ_CANCELLED.
//     global_status returns SPI_IDLE because the queue is empty.
//     cancel_done_count increments after each successful cancel cycle.
//     cancel_failed_count stays unchanged during a healthy cancel test.

use crate::app::test_scenarios::common::delay;
use crate::mcal::cfg::spi_cfg::{
    SPI_SEQUENCE_2, SPI2_CHANNEL_ADDR, SPI2_CHANNEL_CMD, SPI2_CHANNEL_DATA,
};
use crate::mcal::spi::spi::{
    Spi_ASyncTransmit, Spi_Cancel, Spi_GetSequenceResult, Spi_GetStatus, Spi_SetupEB,
};
use crate::mcal::spi::spi_type::{Spi_ReturnType, Spi_SeqResultType, Spi_StatusType};

pub fn run() -> ! {
    let spi2_cmd_tx: [u8; 1] = [0x03];
    let spi2_addr_tx: [u8; 1] = [0x0f];
    let spi2_data_tx: [u8; 8] = [0xaa, 0x55, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc];
    let mut spi2_cmd_rx: [u8; 1] = [0];
    let mut spi2_addr_rx: [u8; 1] = [0];
    let mut spi2_data_rx: [u8; 8] = [0; 8];

    let mut cancel_started = false;
    let mut cancel_done_count: u32 = 0;
    let mut cancel_failed_count: u32 = 0;
    let mut async_last_return = Spi_ReturnType::SPI_E_NOT_OK;
    let mut cancel_last_return = Spi_ReturnType::SPI_E_NOT_OK;

    loop {
        if !cancel_started {
            let _ = Spi_SetupEB(
                SPI2_CHANNEL_CMD,
                spi2_cmd_tx.as_ptr(),
                spi2_cmd_rx.as_mut_ptr(),
                spi2_cmd_tx.len() as u16,
            );
            let _ = Spi_SetupEB(
                SPI2_CHANNEL_ADDR,
                spi2_addr_tx.as_ptr(),
                spi2_addr_rx.as_mut_ptr(),
                spi2_addr_tx.len() as u16,
            );
            let _ = Spi_SetupEB(
                SPI2_CHANNEL_DATA,
                spi2_data_tx.as_ptr(),
                spi2_data_rx.as_mut_ptr(),
                spi2_data_tx.len() as u16,
            );

            async_last_return = Spi_ASyncTransmit(SPI_SEQUENCE_2);
            cancel_last_return = Spi_Cancel(SPI_SEQUENCE_2);
            cancel_started = true;
        }

        let sequence_result = Spi_GetSequenceResult(SPI_SEQUENCE_2);
        let global_status = Spi_GetStatus();

        if async_last_return == Spi_ReturnType::SPI_E_OK
            && cancel_last_return == Spi_ReturnType::SPI_E_OK
            && sequence_result == Some(Spi_SeqResultType::SPI_SEQ_CANCELLED)
            && global_status == Spi_StatusType::SPI_IDLE
        {
            cancel_done_count = cancel_done_count.wrapping_add(1);
            cancel_started = false;
            delay(1000);
        } else if async_last_return == Spi_ReturnType::SPI_E_NOT_OK
            || cancel_last_return == Spi_ReturnType::SPI_E_NOT_OK
            || sequence_result == Some(Spi_SeqResultType::SPI_SEQ_FAILED)
        {
            cancel_failed_count = cancel_failed_count.wrapping_add(1);
            cancel_started = false;
            delay(1000);
        }
    }
}
