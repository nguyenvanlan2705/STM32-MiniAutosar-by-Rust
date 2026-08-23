#![allow(dead_code)]

#[repr(C)]
pub struct RCCRegister {
    pub rcc_cr: u32,
    pub rcc_pllcfgr: u32,
    pub rcc_cfgr: u32,
    reserved_0c: u32,
    pub rcc_ahb1rstr: u32,
    pub rcc_ahb2rstr: u32,
    reserved_18_1f: [u32; 2],
    pub rcc_apb1rstr: u32,
    pub rcc_apb2rstr: u32,
    reserved_28_2f: [u32; 2],
    pub rcc_ahb1enr: u32,
    pub rcc_ahb2enr: u32,
    reserved2: [u32; 2],
    pub rcc_apb1enr: u32,
    pub rcc_apb2enr: u32,
}

const _: () = {
    assert!(core::mem::offset_of!(RCCRegister, rcc_apb1rstr) == 0x20);
    assert!(core::mem::offset_of!(RCCRegister, rcc_ahb1enr) == 0x30);
    assert!(core::mem::offset_of!(RCCRegister, rcc_apb1enr) == 0x40);
};
const RCC: *mut RCCRegister = 0x4002_3800 as *mut RCCRegister;
pub fn get_rcc_register() -> &'static mut RCCRegister {
    unsafe { &mut *RCC }
}
#[repr(u32)]
pub enum CR {
    HSION = 0,
    HSIRDY = 1,
    HSITRIM = 3,
    HSICAL = 8,
    HSEON = 16,
    HSERDY = 17,
    HSEBYP = 18,
    CSSON = 19,
    PLLON = 24,
    PLLRDY = 25,
}
