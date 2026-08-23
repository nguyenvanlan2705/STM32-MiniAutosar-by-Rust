//! STM32F411 peripheral interrupt vectors (IRQ 0 through 85).

use super::handlers::*;
use super::vector::Vector;

#[unsafe(link_section = ".vector_table.interrupts")]
#[unsafe(no_mangle)]
pub static __INTERRUPTS: [Vector; 86] = [
    Vector {
        handler: DefaultHandler,
    }, // 0  WWDG
    Vector {
        handler: DefaultHandler,
    }, // 1  PVD
    Vector {
        handler: DefaultHandler,
    }, // 2  TAMP_STAMP
    Vector {
        handler: DefaultHandler,
    }, // 3  RTC_WKUP
    Vector {
        handler: DefaultHandler,
    }, // 4  FLASH
    Vector {
        handler: DefaultHandler,
    }, // 5  RCC
    Vector {
        handler: EXTI0_IRQHandler,
    }, // 6  EXTI0
    Vector {
        handler: EXTI1_IRQHandler,
    }, // 7  EXTI1
    Vector {
        handler: EXTI2_IRQHandler,
    }, // 8  EXTI2
    Vector {
        handler: EXTI3_IRQHandler,
    }, // 9  EXTI3
    Vector {
        handler: EXTI4_IRQHandler,
    }, // 10 EXTI4
    Vector {
        handler: DefaultHandler,
    }, // 11 DMA1_STREAM0
    Vector {
        handler: DefaultHandler,
    }, // 12 DMA1_STREAM1
    Vector {
        handler: DefaultHandler,
    }, // 13 DMA1_STREAM2
    Vector {
        handler: DefaultHandler,
    }, // 14 DMA1_STREAM3
    Vector {
        handler: DefaultHandler,
    }, // 15 DMA1_STREAM4
    Vector {
        handler: DefaultHandler,
    }, // 16 DMA1_STREAM5
    Vector {
        handler: DefaultHandler,
    }, // 17 DMA1_STREAM6
    Vector {
        handler: ADC_IRQHandler,
    }, // 18 ADC
    Vector { reserved: 0 }, // 19 Reserved
    Vector { reserved: 0 }, // 20 Reserved
    Vector { reserved: 0 }, // 21 Reserved
    Vector { reserved: 0 }, // 22 Reserved
    Vector {
        handler: EXTI9_5_IRQHandler,
    }, // 23 EXTI9_5
    Vector {
        handler: DefaultHandler,
    }, // 24 TIM1_BRK_TIM9
    Vector {
        handler: DefaultHandler,
    }, // 25 TIM1_UP_TIM10
    Vector {
        handler: DefaultHandler,
    }, // 26 TIM1_TRG_COM_TIM11
    Vector {
        handler: DefaultHandler,
    }, // 27 TIM1_CC
    Vector {
        handler: DefaultHandler,
    }, // 28 TIM2
    Vector {
        handler: DefaultHandler,
    }, // 29 TIM3
    Vector {
        handler: DefaultHandler,
    }, // 30 TIM4
    Vector {
        handler: DefaultHandler,
    }, // 31 I2C1_EV
    Vector {
        handler: DefaultHandler,
    }, // 32 I2C1_ER
    Vector {
        handler: DefaultHandler,
    }, // 33 I2C2_EV
    Vector {
        handler: DefaultHandler,
    }, // 34 I2C2_ER
    Vector {
        handler: DefaultHandler,
    }, // 35 SPI1
    Vector {
        handler: DefaultHandler,
    }, // 36 SPI2
    Vector {
        handler: DefaultHandler,
    }, // 37 USART1
    Vector {
        handler: USART2_IRQHandler,
    }, // 38 USART2
    Vector { reserved: 0 }, // 39 Reserved
    Vector {
        handler: EXTI15_10_IRQHandler,
    }, // 40 EXTI15_10
    Vector {
        handler: DefaultHandler,
    }, // 41 RTC_ALARM
    Vector {
        handler: DefaultHandler,
    }, // 42 OTG_FS_WKUP
    Vector { reserved: 0 }, // 43 Reserved
    Vector { reserved: 0 }, // 44 Reserved
    Vector { reserved: 0 }, // 45 Reserved
    Vector { reserved: 0 }, // 46 Reserved
    Vector {
        handler: DefaultHandler,
    }, // 47 DMA1_STREAM7
    Vector { reserved: 0 }, // 48 Reserved
    Vector {
        handler: DefaultHandler,
    }, // 49 SDIO
    Vector {
        handler: DefaultHandler,
    }, // 50 TIM5
    Vector {
        handler: DefaultHandler,
    }, // 51 SPI3
    Vector { reserved: 0 }, // 52 Reserved
    Vector { reserved: 0 }, // 53 Reserved
    Vector { reserved: 0 }, // 54 Reserved
    Vector { reserved: 0 }, // 55 Reserved
    Vector {
        handler: DefaultHandler,
    }, // 56 DMA2_STREAM0
    Vector {
        handler: DefaultHandler,
    }, // 57 DMA2_STREAM1
    Vector {
        handler: DefaultHandler,
    }, // 58 DMA2_STREAM2
    Vector {
        handler: DefaultHandler,
    }, // 59 DMA2_STREAM3
    Vector {
        handler: DefaultHandler,
    }, // 60 DMA2_STREAM4
    Vector { reserved: 0 }, // 61 Reserved
    Vector { reserved: 0 }, // 62 Reserved
    Vector { reserved: 0 }, // 63 Reserved
    Vector { reserved: 0 }, // 64 Reserved
    Vector { reserved: 0 }, // 65 Reserved
    Vector { reserved: 0 }, // 66 Reserved
    Vector {
        handler: DefaultHandler,
    }, // 67 OTG_FS
    Vector {
        handler: DefaultHandler,
    }, // 68 DMA2_STREAM5
    Vector {
        handler: DefaultHandler,
    }, // 69 DMA2_STREAM6
    Vector {
        handler: DefaultHandler,
    }, // 70 DMA2_STREAM7
    Vector {
        handler: DefaultHandler,
    }, // 71 USART6
    Vector {
        handler: DefaultHandler,
    }, // 72 I2C3_EV
    Vector {
        handler: DefaultHandler,
    }, // 73 I2C3_ER
    Vector { reserved: 0 }, // 74 Reserved
    Vector { reserved: 0 }, // 75 Reserved
    Vector { reserved: 0 }, // 76 Reserved
    Vector { reserved: 0 }, // 77 Reserved
    Vector { reserved: 0 }, // 78 Reserved
    Vector { reserved: 0 }, // 79 Reserved
    Vector { reserved: 0 }, // 80 Reserved
    Vector {
        handler: DefaultHandler,
    }, // 81 FPU
    Vector { reserved: 0 }, // 82 Reserved
    Vector { reserved: 0 }, // 83 Reserved
    Vector {
        handler: DefaultHandler,
    }, // 84 SPI4
    Vector {
        handler: DefaultHandler,
    }, // 85 SPI5
];
