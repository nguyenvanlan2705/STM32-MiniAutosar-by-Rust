//! Peripheral IRQ callbacks shared by the STM32F407 and STM32F411 variants.

use crate::mcal::interrupcallback::{exti_group_irq_handler, exti_irq_handler};
use crate::mcal::usart::usart_irq_handler;
use crate::register::syscfg_type::EXTILINE;
use crate::register::usart_type::UsartNumber;

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn DefaultHandler() {
    loop {
        cortex_m::asm::nop();
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn USART2_IRQHandler() {
    usart_irq_handler(UsartNumber::USART2);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn EXTI0_IRQHandler() {
    exti_irq_handler(EXTILINE::LINE0);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn EXTI1_IRQHandler() {
    exti_irq_handler(EXTILINE::LINE1);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn EXTI2_IRQHandler() {
    exti_irq_handler(EXTILINE::LINE2);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn EXTI3_IRQHandler() {
    exti_irq_handler(EXTILINE::LINE3);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn EXTI4_IRQHandler() {
    exti_irq_handler(EXTILINE::LINE4);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn EXTI9_5_IRQHandler() {
    exti_group_irq_handler(&[
        EXTILINE::LINE5,
        EXTILINE::LINE6,
        EXTILINE::LINE7,
        EXTILINE::LINE8,
        EXTILINE::LINE9,
    ]);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn EXTI15_10_IRQHandler() {
    exti_group_irq_handler(&[
        EXTILINE::LINE10,
        EXTILINE::LINE11,
        EXTILINE::LINE12,
        EXTILINE::LINE13,
        EXTILINE::LINE14,
        EXTILINE::LINE15,
    ]);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn ADC_IRQHandler() {
    // ADC interrupt support will be connected here when the ADC interrupt mode
    // is implemented. Polling conversion does not enable this interrupt.
}
