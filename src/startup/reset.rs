//! Reset handler shared by all supported Cortex-M4F variants.

unsafe extern "C" {
    static mut _sbss: u32;
    static mut _ebss: u32;
    static mut _sdata: u32;
    static mut _edata: u32;
    static _sidata: u32;
}

/// Reset entry called by the processor through the vector table.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Reset() -> ! {
    unsafe {
        zero_bss();
        initialize_data();
        enable_fpu();
    }

    crate::main()
}

unsafe fn zero_bss() {
    let mut destination = &raw mut _sbss;
    let end = &raw const _ebss;

    while destination < end.cast_mut() {
        unsafe {
            core::ptr::write_volatile(destination, 0);
            destination = destination.add(1);
        }
    }
}

unsafe fn initialize_data() {
    let mut destination = &raw mut _sdata;
    let end = &raw const _edata;
    let mut source = &raw const _sidata;

    while destination < end.cast_mut() {
        unsafe {
            core::ptr::write_volatile(destination, core::ptr::read(source));
            destination = destination.add(1);
            source = source.add(1);
        }
    }
}

unsafe fn enable_fpu() {
    const SCB_CPACR: *mut u32 = 0xE000_ED88 as *mut u32;

    unsafe {
        let cpacr = core::ptr::read_volatile(SCB_CPACR);
        core::ptr::write_volatile(SCB_CPACR, cpacr | (0b1111 << 20));
    }

    cortex_m::asm::dsb();
    cortex_m::asm::isb();
}

#[unsafe(link_section = ".vector_table.reset_vector")]
#[unsafe(no_mangle)]
pub static __RESET_VECTOR: unsafe extern "C" fn() -> ! = Reset;
