#![allow(dead_code)]
pub type PduLengthType = u32;

pub struct PduInfoType {
    pub data: *const u8,
    pub length: PduLengthType,
}
pub type PduIdType = u16;
