//! STM32F407 peripheral interrupt vectors (IRQ 0 through 81).

use super::handlers::*;
use super::vector::Vector;

#[unsafe(link_section = ".vector_table.interrupts")]
#[unsafe(no_mangle)]
pub static __INTERRUPTS: [Vector; 82] = [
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
    Vector {
        handler: DefaultHandler,
    }, // 19 CAN1_TX
    Vector {
        handler: DefaultHandler,
    }, // 20 CAN1_RX0
    Vector {
        handler: DefaultHandler,
    }, // 21 CAN1_RX1
    Vector {
        handler: DefaultHandler,
    }, // 22 CAN1_SCE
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
    Vector {
        handler: DefaultHandler,
    }, // 39 USART3
    Vector {
        handler: EXTI15_10_IRQHandler,
    }, // 40 EXTI15_10
    Vector {
        handler: DefaultHandler,
    }, // 41 RTC_ALARM
    Vector {
        handler: DefaultHandler,
    }, // 42 OTG_FS_WKUP
    Vector {
        handler: DefaultHandler,
    }, // 43 TIM8_BRK_TIM12
    Vector {
        handler: DefaultHandler,
    }, // 44 TIM8_UP_TIM13
    Vector {
        handler: DefaultHandler,
    }, // 45 TIM8_TRG_COM_TIM14
    Vector {
        handler: DefaultHandler,
    }, // 46 TIM8_CC
    Vector {
        handler: DefaultHandler,
    }, // 47 DMA1_STREAM7
    Vector {
        handler: DefaultHandler,
    }, // 48 FSMC
    Vector {
        handler: DefaultHandler,
    }, // 49 SDIO
    Vector {
        handler: DefaultHandler,
    }, // 50 TIM5
    Vector {
        handler: DefaultHandler,
    }, // 51 SPI3
    Vector {
        handler: DefaultHandler,
    }, // 52 UART4
    Vector {
        handler: DefaultHandler,
    }, // 53 UART5
    Vector {
        handler: DefaultHandler,
    }, // 54 TIM6_DAC
    Vector {
        handler: DefaultHandler,
    }, // 55 TIM7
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
    Vector {
        handler: DefaultHandler,
    }, // 61 ETH
    Vector {
        handler: DefaultHandler,
    }, // 62 ETH_WKUP
    Vector {
        handler: DefaultHandler,
    }, // 63 CAN2_TX
    Vector {
        handler: DefaultHandler,
    }, // 64 CAN2_RX0
    Vector {
        handler: DefaultHandler,
    }, // 65 CAN2_RX1
    Vector {
        handler: DefaultHandler,
    }, // 66 CAN2_SCE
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
    Vector {
        handler: DefaultHandler,
    }, // 74 OTG_HS_EP1_OUT
    Vector {
        handler: DefaultHandler,
    }, // 75 OTG_HS_EP1_IN
    Vector {
        handler: DefaultHandler,
    }, // 76 OTG_HS_WKUP
    Vector {
        handler: DefaultHandler,
    }, // 77 OTG_HS
    Vector {
        handler: DefaultHandler,
    }, // 78 DCMI
    Vector {
        handler: DefaultHandler,
    }, // 79 CRYP
    Vector {
        handler: DefaultHandler,
    }, // 80 HASH_RNG
    Vector {
        handler: DefaultHandler,
    }, // 81 FPU
];
