#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SPINumberType {
    SPI1,
    SPI2,
    SPI3,
    #[cfg(feature = "stm32f411")]
    SPI4,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SPI_Register {
    pub cr1: u32,
    pub cr2: u32,
    pub sr: u32,
    pub dr: u32,
    pub crcpr: u32,
    pub rxcrcr: u32,
    pub txcrcr: u32,
    pub i2scfgr: u32,
    pub i2spr: u32,
}

const _: () = assert!(core::mem::size_of::<SPI_Register>() == 0x24);

// SPI1..SPI3 have identical base addresses on STM32F407 and STM32F411.
const SPI1_BASE_ADDRESS: usize = 0x4001_3000;
const SPI2_BASE_ADDRESS: usize = 0x4000_3800;
const SPI3_BASE_ADDRESS: usize = 0x4000_3C00;

// STM32F411 provides SPI4 at this address. STM32F407 does not provide SPI4.
#[cfg(feature = "stm32f411")]
const SPI4_BASE_ADDRESS: usize = 0x4001_3400;

pub fn get_spi_register(spi_number: SPINumberType) -> Option<*mut SPI_Register> {
    match spi_number {
        SPINumberType::SPI1 => Some(SPI1_BASE_ADDRESS as *mut SPI_Register),
        SPINumberType::SPI2 => Some(SPI2_BASE_ADDRESS as *mut SPI_Register),
        SPINumberType::SPI3 => Some(SPI3_BASE_ADDRESS as *mut SPI_Register),
        #[cfg(feature = "stm32f411")]
        SPINumberType::SPI4 => Some(SPI4_BASE_ADDRESS as *mut SPI_Register),
    }
}
