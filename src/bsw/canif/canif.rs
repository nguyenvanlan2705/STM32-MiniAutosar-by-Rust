#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::bsw::canif::canif_type::*;
use crate::bsw::cfg::canif_cfg::*;
use crate::mcal::can::can_type::*;

pub fn CanIf_Ịnit(config: *const CanIf_ConfigType) {
    if (config.is_null()) { /* DET Error report */
    } else {
        unsafe {
            CANIF_CFG_PTR = Some(&*config);
            let mut controller: usize = 0;
            while controller < CANIF_NUMBER_OF_CONTROLLER {
                CANIF_CONTROLLER_STATUS[controller].controller_mode =
                    Can_ControllerStateType::CAN_CS_STOPPED;
                CANIF_CONTROLLER_STATUS[controller].pdu_mode = CanIf_PduModeType::CANIF_OFFLINE;
                controller += 1;
            }

            CANIF_INITIALIZED = CanIf_InitStatusType::CANIF_INIT;
        }
    }
}
