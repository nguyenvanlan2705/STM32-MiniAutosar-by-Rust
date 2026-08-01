pub fn delay(count: u32) {
    for _ in 0..count {
        cortex_m::asm::nop();
    }
}
