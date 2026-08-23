#![allow(dead_code)]

use crate::mcal::cfg::spi_cfg::{SPI_MASTER_STATUS, SPI_RX_DATA, SPI_TX_DATA};
use crate::mcal::spi::spi_internal_type::SPIMasterStatus;
use crate::mcal::spi::spi_type::Spi_ReturnType;
use crate::register::spi::{
    r_spi_clear_overrun_flag, r_spi_is_busy, r_spi_is_overrun, r_spi_is_receive_complete,
    r_spi_is_transmit_complete, r_spi_read_data_8bit_non_blocking,
    r_spi_write_data_8bit_non_blocking,
};
use crate::register::spi_type::SPINumberType;
use core::sync::atomic::Ordering;

fn spi_get_buffer_index(spi_number: SPINumberType) -> Option<usize> {
    match spi_number {
        SPINumberType::SPI1 => Some(0),
        SPINumberType::SPI2 => Some(1),
        SPINumberType::SPI3 => Some(2),
        #[cfg(feature = "stm32f411")]
        SPINumberType::SPI4 => None,
    }
}

fn spi_get_master_status(spi_number: SPINumberType) -> SPIMasterStatus {
    if let Some(index) = spi_get_buffer_index(spi_number) {
        match SPI_MASTER_STATUS[index].load(Ordering::SeqCst) {
            0 => SPIMasterStatus::SPI_MASTER_IDLE,
            1 => SPIMasterStatus::SPI_MASTER_REQUESTED,
            2 => SPIMasterStatus::SPI_MASTER_BUSY,
            3 => SPIMasterStatus::SPI_MASTER_COMPLETE,
            4 => SPIMasterStatus::SPI_MASTER_TIMEOUT,
            5 => SPIMasterStatus::SPI_MASTER_OVERRUN,
            6 => SPIMasterStatus::SPI_MASTER_ERROR,
            _ => SPIMasterStatus::SPI_MASTER_ERROR,
        }
    } else {
        SPIMasterStatus::SPI_MASTER_ERROR
    }
}

fn spi_set_master_status(spi_number: SPINumberType, status: SPIMasterStatus) {
    if let Some(index) = spi_get_buffer_index(spi_number) {
        SPI_MASTER_STATUS[index].store(status as u8, Ordering::SeqCst);
    }
}

fn spi_save_tx_data(spi_number: SPINumberType, data: u8) {
    if let Some(index) = spi_get_buffer_index(spi_number) {
        SPI_TX_DATA[index].store(data, Ordering::SeqCst);
    }
}

fn spi_clear_tx_data(spi_number: SPINumberType) {
    if let Some(index) = spi_get_buffer_index(spi_number) {
        SPI_TX_DATA[index].store(0, Ordering::SeqCst);
    }
}

fn spi_get_tx_data(spi_number: SPINumberType) -> Option<u8> {
    spi_get_buffer_index(spi_number).map(|index| SPI_TX_DATA[index].load(Ordering::SeqCst))
}

fn spi_save_rx_data(spi_number: SPINumberType, data: u8) {
    if let Some(index) = spi_get_buffer_index(spi_number) {
        SPI_RX_DATA[index].store(data, Ordering::SeqCst);
    }
}

pub(crate) fn spi_master_start_to_transfer(
    spi_number: SPINumberType,
    tx_data: u8,
) -> Spi_ReturnType {
    if spi_get_buffer_index(spi_number).is_none() {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if r_spi_is_overrun(spi_number) {
        r_spi_clear_overrun_flag(spi_number);
        spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_OVERRUN);
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if r_spi_is_busy(spi_number) {
        spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_ERROR);
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if !r_spi_is_transmit_complete(spi_number) {
        spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_ERROR);
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    spi_clear_tx_data(spi_number);
    spi_save_tx_data(spi_number, tx_data);
    spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_REQUESTED);
    Spi_ReturnType::SPI_E_OK
}

pub(crate) fn spi_master_is_complete(spi_number: SPINumberType) -> bool {
    spi_get_master_status(spi_number) == SPIMasterStatus::SPI_MASTER_COMPLETE
}

pub(crate) fn spi_master_reset(spi_number: SPINumberType) {
    spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_IDLE);
}

pub fn spi_mainfunction_master(spi_number: SPINumberType, rx_data: *mut u8) {
    match spi_get_master_status(spi_number) {
        SPIMasterStatus::SPI_MASTER_IDLE => {}
        SPIMasterStatus::SPI_MASTER_REQUESTED => {
            if r_spi_is_transmit_complete(spi_number) {
                if let Some(tx_data) = spi_get_tx_data(spi_number) {
                    r_spi_write_data_8bit_non_blocking(spi_number, tx_data);
                    spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_BUSY);
                } else {
                    spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_ERROR);
                }
            }
        }
        SPIMasterStatus::SPI_MASTER_BUSY => {
            if r_spi_is_receive_complete(spi_number) {
                if let Some(rx_data_val) = r_spi_read_data_8bit_non_blocking(spi_number) {
                    spi_save_rx_data(spi_number, rx_data_val);
                    if !rx_data.is_null() {
                        unsafe {
                            *rx_data = rx_data_val;
                        }
                    }
                    spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_COMPLETE);
                }
            }
        }
        SPIMasterStatus::SPI_MASTER_COMPLETE => {}
        SPIMasterStatus::SPI_MASTER_TIMEOUT => {}
        SPIMasterStatus::SPI_MASTER_OVERRUN | SPIMasterStatus::SPI_MASTER_ERROR => {
            spi_set_master_status(spi_number, SPIMasterStatus::SPI_MASTER_IDLE);
        }
    }
}

pub fn spi_wait_tx_ready(spi_number: SPINumberType, timeout: u32) -> Spi_ReturnType {
    let mut elapsed = 0;
    while !r_spi_is_transmit_complete(spi_number) {
        if elapsed >= timeout {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        elapsed += 1;
    }
    Spi_ReturnType::SPI_E_OK
}

pub fn spi_wait_rx_ready(spi_number: SPINumberType, timeout: u32) -> Spi_ReturnType {
    let mut elapsed = 0;
    while !r_spi_is_receive_complete(spi_number) {
        if elapsed >= timeout {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        elapsed += 1;
    }
    Spi_ReturnType::SPI_E_OK
}

pub fn spi_wait_tx_rx_not_busy(spi_number: SPINumberType, timeout: u32) -> Spi_ReturnType {
    let mut elapsed = 0;
    while r_spi_is_busy(spi_number) {
        if elapsed >= timeout {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        elapsed += 1;
    }
    Spi_ReturnType::SPI_E_OK
}

pub fn spi_master_transfer_byte(
    spi_number: SPINumberType,
    tx_data: u8,
    rx_data: &mut u8,
) -> Spi_ReturnType {
    if spi_wait_tx_ready(spi_number, 1000) != Spi_ReturnType::SPI_E_OK {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    r_spi_write_data_8bit_non_blocking(spi_number, tx_data);
    if spi_wait_rx_ready(spi_number, 1000) != Spi_ReturnType::SPI_E_OK {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if let Some(value) = r_spi_read_data_8bit_non_blocking(spi_number) {
        *rx_data = value;
        Spi_ReturnType::SPI_E_OK
    } else {
        Spi_ReturnType::SPI_E_NOT_OK
    }
}
