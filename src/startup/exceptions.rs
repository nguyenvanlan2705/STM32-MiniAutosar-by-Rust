//! Cortex-M4 core exception handlers shared by all MCU variants.

use super::vector::Vector;
use crate::mcal::mcu::systick_1ms_handler;

macro_rules! blocking_exception {
    ($name:ident) => {
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $name() {
            loop {
                cortex_m::asm::nop();
            }
        }
    };
}

blocking_exception!(NMI);
blocking_exception!(HardFault);
blocking_exception!(MemManage);
blocking_exception!(BusFault);
blocking_exception!(UsageFault);
blocking_exception!(SVCall);
blocking_exception!(DebugMonitor);
blocking_exception!(PendSV);

#[unsafe(no_mangle)]
unsafe extern "C" fn SysTick_Handler() {
    systick_1ms_handler();
}

/// Core exception vectors 2 through 15. The initial MSP and Reset entries are
/// emitted separately by the linker script and reset module.
#[unsafe(link_section = ".vector_table.exceptions")]
#[unsafe(no_mangle)]
pub static __EXCEPTIONS: [Vector; 14] = [
    Vector { handler: NMI },       // 2  NMI
    Vector { handler: HardFault }, // 3  HardFault
    Vector { handler: MemManage }, // 4  MemManage
    Vector { handler: BusFault },  // 5  BusFault
    Vector {
        handler: UsageFault,
    }, // 6  UsageFault
    Vector { reserved: 0 },        // 7  Reserved
    Vector { reserved: 0 },        // 8  Reserved
    Vector { reserved: 0 },        // 9  Reserved
    Vector { reserved: 0 },        // 10 Reserved
    Vector { handler: SVCall },    // 11 SVCall
    Vector {
        handler: DebugMonitor,
    }, // 12 DebugMonitor
    Vector { reserved: 0 },        // 13 Reserved
    Vector { handler: PendSV },    // 14 PendSV
    Vector {
        handler: SysTick_Handler,
    }, // 15 SysTick
];
