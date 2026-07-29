#![no_std]
#![no_main]

use panic_halt as _;
use stm32f4 as _;
mod app;
mod bsw;
mod mcal;
mod register;
mod startup;
use crate::bsw::services::scheduler::scheduler_oneshot_task;
use crate::bsw::{
    cfg::comm_cfg::ComMUser,
    management::comm::{comm::comm_requestcommode, comm_type::ComMRequestedMode},
};
use crate::mcal::cfg::spi_cfg::{
    SPI_SEQUENCE_2, SPI2_CHANNEL_ADDR, SPI2_CHANNEL_CMD, SPI2_CHANNEL_DATA,
};
use crate::mcal::spi::spi::{
    Spi_ASyncTransmit, Spi_GetChannelResult, Spi_GetJobResult, Spi_GetSequenceResult,
    Spi_GetStatus, Spi_MainFunction_Handling, Spi_SetupEB,
};
use crate::mcal::spi::spi_type::{
    Spi_ChannelResultType, Spi_JobResultType, Spi_ReturnType, Spi_SeqResultType, Spi_StatusType,
};
fn delay(count: u32) {
    for _ in 0..count {
        cortex_m::asm::nop();
    }
}
pub fn main() -> ! {
    scheduler_oneshot_task();
    comm_requestcommode(ComMUser::APP_GPIO, ComMRequestedMode::FULL_COMMUNICATION);

    let spi2_cmd_tx: [u8; 1] = [0x03];
    let spi2_addr_tx: [u8; 1] = [0x0f];
    let spi2_data_tx: [u8; 8] = [0xaa, 0x55, 0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc];
    let mut spi2_cmd_rx: [u8; 1] = [0];
    let mut spi2_addr_rx: [u8; 1] = [0];
    let mut spi2_data_rx: [u8; 8] = [0; 8];

    let mut async_started = false;
    let mut async_done_count: u32 = 0;
    let mut async_failed_count: u32 = 0;

    loop {
        if !async_started {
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

            let async_last_return = Spi_ASyncTransmit(SPI_SEQUENCE_2);
            async_started = async_last_return == Spi_ReturnType::SPI_E_OK;
        }

        Spi_MainFunction_Handling();

        let sequence_result = Spi_GetSequenceResult(SPI_SEQUENCE_2);
        let job_result = Spi_GetJobResult(1);
        let cmd_channel_result = Spi_GetChannelResult(SPI2_CHANNEL_CMD);
        let addr_channel_result = Spi_GetChannelResult(SPI2_CHANNEL_ADDR);
        let data_channel_result = Spi_GetChannelResult(SPI2_CHANNEL_DATA);
        let global_status = Spi_GetStatus();

        if sequence_result == Some(Spi_SeqResultType::SPI_SEQ_OK) {
            async_done_count = async_done_count.wrapping_add(1);
            async_started = false;
            delay(100000);
        } else if sequence_result == Some(Spi_SeqResultType::SPI_SEQ_FAILED)
            || job_result == Some(Spi_JobResultType::SPI_JOB_FAILED)
            || cmd_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || addr_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
            || data_channel_result == Some(Spi_ChannelResultType::SPI_CH_FAILED)
        {
            async_failed_count = async_failed_count.wrapping_add(1);
            async_started = false;
            delay(100000);
        }

        if global_status == Spi_StatusType::SPI_IDLE && !async_started {
            delay(10000);
        }
    }
}
