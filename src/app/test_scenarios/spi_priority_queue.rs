// Test name:
//     SPI async sequence priority queue
//
// Description:
//     Queues three independent async sequences in low-to-high priority order.
//     The SPI scheduler should select the queued sequence whose next Job has
//     the highest priority, even though that sequence was submitted last.
//
// Input/setup:
//     Submit order:
//         SPI_SEQUENCE_1 -> SPI_JOB_0 on SPI1, priority 1, IB channels
//         SPI_SEQUENCE_2 -> SPI_JOB_1 on SPI2, priority 2, EB channels
//         SPI_SEQUENCE_3 -> SPI_JOB_2 on SPI3, priority 3, IB channels
//
// Expected output:
//     Expected execution order is SPI_SEQUENCE_3, then SPI_SEQUENCE_2,
//     then SPI_SEQUENCE_1.
//     sequence3_done_count should increment before sequence2_done_count.
//     sequence2_done_count should increment before sequence1_done_count.
//     async_done_count increments after all three sequences complete.
//     async_failed_count stays unchanged during a healthy transfer.

use crate::app::test_scenarios::common::delay;
use crate::mcal::cfg::spi_cfg::{
    SPI_SEQUENCE_1, SPI_SEQUENCE_2, SPI_SEQUENCE_3, SPI1_CHANNEL_ADDR, SPI1_CHANNEL_CMD,
    SPI1_CHANNEL_DATA, SPI2_CHANNEL_ADDR, SPI2_CHANNEL_CMD, SPI2_CHANNEL_DATA, SPI3_CHANNEL_ADDR,
    SPI3_CHANNEL_CMD, SPI3_CHANNEL_DATA,
};
use crate::mcal::spi::spi::{
    Spi_ASyncTransmit, Spi_GetChannelResult, Spi_GetJobResult, Spi_GetSequenceResult,
    Spi_GetStatus, Spi_MainFunction_Handling, Spi_ReadIB, Spi_SetupEB, Spi_WriteIB,
};
use crate::mcal::spi::spi_type::{
    Spi_ChannelResultType, Spi_JobResultType, Spi_ReturnType, Spi_SeqResultType, Spi_StatusType,
};

pub fn run() -> ! {
    let spi1_cmd_tx: [u8; 1] = [0x9f];
    let spi1_addr_tx: [u8; 1] = [0x00];
    let spi1_data_tx: [u8; 8] = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];
    let mut spi1_cmd_rx: [u8; 1] = [0];
    let mut spi1_addr_rx: [u8; 1] = [0];
    let mut spi1_data_rx: [u8; 8] = [0; 8];

    let spi2_cmd_tx: [u8; 1] = [0x03];
    let spi2_addr_tx: [u8; 1] = [0x0f];
    let spi2_data_tx: [u8; 8] = [0xaa, 0x55, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc];
    let mut spi2_cmd_rx: [u8; 1] = [0];
    let mut spi2_addr_rx: [u8; 1] = [0];
    let mut spi2_data_rx: [u8; 8] = [0; 8];

    let spi3_cmd_tx: [u8; 1] = [0xa5];
    let spi3_addr_tx: [u8; 1] = [0x5a];
    let spi3_data_tx: [u8; 8] = [0xde, 0xad, 0xbe, 0xef, 0xca, 0xfe, 0x12, 0x34];
    let mut spi3_cmd_rx: [u8; 1] = [0];
    let mut spi3_addr_rx: [u8; 1] = [0];
    let mut spi3_data_rx: [u8; 8] = [0; 8];

    let mut async_batch_started = false;
    let mut async_done_count: u32 = 0;
    let mut async_failed_count: u32 = 0;
    let mut sequence1_done_count: u32 = 0;
    let mut sequence2_done_count: u32 = 0;
    let mut sequence3_done_count: u32 = 0;
    let mut sequence1_last_result = None;
    let mut sequence2_last_result = None;
    let mut sequence3_last_result = None;

    loop {
        if !async_batch_started {
            let _ = Spi_WriteIB(SPI1_CHANNEL_CMD, &spi1_cmd_tx);
            let _ = Spi_WriteIB(SPI1_CHANNEL_ADDR, &spi1_addr_tx);
            let _ = Spi_WriteIB(SPI1_CHANNEL_DATA, &spi1_data_tx);
            let _ = Spi_WriteIB(SPI3_CHANNEL_CMD, &spi3_cmd_tx);
            let _ = Spi_WriteIB(SPI3_CHANNEL_ADDR, &spi3_addr_tx);
            let _ = Spi_WriteIB(SPI3_CHANNEL_DATA, &spi3_data_tx);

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

            let sequence1_start_return = Spi_ASyncTransmit(SPI_SEQUENCE_1);
            let sequence2_start_return = Spi_ASyncTransmit(SPI_SEQUENCE_2);
            let sequence3_start_return = Spi_ASyncTransmit(SPI_SEQUENCE_3);
            async_batch_started = sequence1_start_return == Spi_ReturnType::SPI_E_OK
                && sequence2_start_return == Spi_ReturnType::SPI_E_OK
                && sequence3_start_return == Spi_ReturnType::SPI_E_OK;
        }

        Spi_MainFunction_Handling();

        let sequence1_result = Spi_GetSequenceResult(SPI_SEQUENCE_1);
        let sequence2_result = Spi_GetSequenceResult(SPI_SEQUENCE_2);
        let sequence3_result = Spi_GetSequenceResult(SPI_SEQUENCE_3);
        let job0_result = Spi_GetJobResult(0);
        let job1_result = Spi_GetJobResult(1);
        let job2_result = Spi_GetJobResult(2);
        let spi1_cmd_channel_result = Spi_GetChannelResult(SPI1_CHANNEL_CMD);
        let spi1_addr_channel_result = Spi_GetChannelResult(SPI1_CHANNEL_ADDR);
        let spi1_data_channel_result = Spi_GetChannelResult(SPI1_CHANNEL_DATA);
        let spi2_cmd_channel_result = Spi_GetChannelResult(SPI2_CHANNEL_CMD);
        let spi2_addr_channel_result = Spi_GetChannelResult(SPI2_CHANNEL_ADDR);
        let spi2_data_channel_result = Spi_GetChannelResult(SPI2_CHANNEL_DATA);
        let spi3_cmd_channel_result = Spi_GetChannelResult(SPI3_CHANNEL_CMD);
        let spi3_addr_channel_result = Spi_GetChannelResult(SPI3_CHANNEL_ADDR);
        let spi3_data_channel_result = Spi_GetChannelResult(SPI3_CHANNEL_DATA);
        let global_status = Spi_GetStatus();

        if sequence1_result == Some(Spi_SeqResultType::SPI_SEQ_OK)
            && sequence1_last_result != Some(Spi_SeqResultType::SPI_SEQ_OK)
        {
            sequence1_done_count = sequence1_done_count.wrapping_add(1);
            let _ = Spi_ReadIB(SPI1_CHANNEL_CMD, &mut spi1_cmd_rx);
            let _ = Spi_ReadIB(SPI1_CHANNEL_ADDR, &mut spi1_addr_rx);
            let _ = Spi_ReadIB(SPI1_CHANNEL_DATA, &mut spi1_data_rx);
        }

        if sequence2_result == Some(Spi_SeqResultType::SPI_SEQ_OK)
            && sequence2_last_result != Some(Spi_SeqResultType::SPI_SEQ_OK)
        {
            sequence2_done_count = sequence2_done_count.wrapping_add(1);
        }

        if sequence3_result == Some(Spi_SeqResultType::SPI_SEQ_OK)
            && sequence3_last_result != Some(Spi_SeqResultType::SPI_SEQ_OK)
        {
            sequence3_done_count = sequence3_done_count.wrapping_add(1);
            let _ = Spi_ReadIB(SPI3_CHANNEL_CMD, &mut spi3_cmd_rx);
            let _ = Spi_ReadIB(SPI3_CHANNEL_ADDR, &mut spi3_addr_rx);
            let _ = Spi_ReadIB(SPI3_CHANNEL_DATA, &mut spi3_data_rx);
        }

        sequence1_last_result = sequence1_result;
        sequence2_last_result = sequence2_result;
        sequence3_last_result = sequence3_result;

        if sequence1_result == Some(Spi_SeqResultType::SPI_SEQ_OK)
            && sequence2_result == Some(Spi_SeqResultType::SPI_SEQ_OK)
            && sequence3_result == Some(Spi_SeqResultType::SPI_SEQ_OK)
        {
            async_done_count = async_done_count.wrapping_add(1);
            async_batch_started = false;
            sequence1_last_result = None;
            sequence2_last_result = None;
            sequence3_last_result = None;
            delay(1000);
        } else if sequence1_result == Some(Spi_SeqResultType::SPI_SEQ_FAILED)
            || sequence2_result == Some(Spi_SeqResultType::SPI_SEQ_FAILED)
            || sequence3_result == Some(Spi_SeqResultType::SPI_SEQ_FAILED)
            || job0_result == Some(Spi_JobResultType::SPI_JOB_FAILED)
            || job1_result == Some(Spi_JobResultType::SPI_JOB_FAILED)
            || job2_result == Some(Spi_JobResultType::SPI_JOB_FAILED)
            || spi1_cmd_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || spi1_addr_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || spi1_data_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || spi2_cmd_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || spi2_addr_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || spi2_data_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || spi3_cmd_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || spi3_addr_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || spi3_data_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
        {
            async_failed_count = async_failed_count.wrapping_add(1);
            async_batch_started = false;
            sequence1_last_result = None;
            sequence2_last_result = None;
            sequence3_last_result = None;
            delay(1000);
        }

        if global_status == Spi_StatusType::SPI_IDLE && !async_batch_started {
            delay(100);
        }
    }
}
