#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(non_camel_case_types)]

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsartRegister {
    pub SR: u32,   // Status Register
    pub DR: u32,   // Data Register
    pub BRR: u32,  // Baud Rate Register
    pub CR1: u32,  // Control Register 1
    pub CR2: u32,  // Control Register 2
    pub CR3: u32,  // Control Register 3
    pub GTPR: u32, // Guard time and prescaler register
}

const _: () = assert!(core::mem::size_of::<UsartRegister>() == 0x1C);

// The currently supported USART instances have identical base addresses on
// STM32F407 and STM32F411.
const USART1_BASE_ADDRESS: usize = 0x4001_1000;
const USART2_BASE_ADDRESS: usize = 0x4000_4400;
const USART6_BASE_ADDRESS: usize = 0x4001_1400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsartNumber {
    USART1 = 1,
    USART2 = 2,
    USART6 = 6,
}
pub fn get_usart_register(usart_number: UsartNumber) -> Option<*mut UsartRegister> {
    match usart_number {
        UsartNumber::USART1 => Some(USART1_BASE_ADDRESS as *mut UsartRegister),
        UsartNumber::USART2 => Some(USART2_BASE_ADDRESS as *mut UsartRegister),
        UsartNumber::USART6 => Some(USART6_BASE_ADDRESS as *mut UsartRegister),
    }
}
