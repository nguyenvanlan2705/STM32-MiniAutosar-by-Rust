pub mod cfg;

pub mod adc;
#[cfg(feature = "stm32f407")]
pub mod can;
pub mod can_external;
pub mod dio;
pub mod exti;
pub mod gpt;
pub mod interrupcallback;
pub mod mcu;
pub mod port;
pub mod pwm;
pub mod spi;
pub mod usart;
pub mod wdg;

pub mod external;

pub mod adc_type {
    pub use super::adc::adc_internaltype::*;
    pub use super::adc::adc_type::*;
}

pub mod can_type {
    #![allow(unused_imports)]

    pub use super::can_external::can_type::*;
}

pub mod dio_type {
    pub use super::dio::dio_type::*;
}

pub mod exti_type {
    pub use super::exti::exti_type::*;
}

pub mod mcu_type {
    #![allow(unused_imports)]

    pub use super::mcu::mcu_type::*;
}

pub mod spi_type {
    pub use super::spi::spi_internal_type::*;
    pub use super::spi::spi_type::*;
}

pub mod usart_type {
    pub use super::usart::usart_type::*;
}
