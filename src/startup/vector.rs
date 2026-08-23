/// One entry in an exception or peripheral interrupt vector table.
#[repr(C)]
pub(super) union Vector {
    pub handler: unsafe extern "C" fn(),
    pub reserved: usize,
}
