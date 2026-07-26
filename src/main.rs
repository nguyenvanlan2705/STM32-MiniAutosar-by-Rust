#![no_std]
#![no_main]
use panic_halt as _;
use stm32f4 as _;
mod app;
mod bsw;
mod mcal;
mod register;
mod startup;
use crate::bsw::services::scheduler::{scheduler_mainfunction, scheduler_oneshot_task};
use crate::bsw::{
    cfg::comm_cfg::ComMUser,
    management::comm::{comm::comm_requestcommode, comm_type::ComMRequestedMode},
};

pub fn main() -> ! {
    scheduler_oneshot_task();
    comm_requestcommode(ComMUser::APP_GPIO, ComMRequestedMode::FULL_COMMUNICATION);
    loop {
        scheduler_mainfunction();
    }
}
