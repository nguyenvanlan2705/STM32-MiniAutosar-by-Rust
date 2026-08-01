#![allow(dead_code)]
#![allow(non_snake_case)]

use crate::mcal::cfg::spi_cfg::{
    SPI_ASYNC_MODE, SPI_ASYNC_RUNTIME, SPI_CHANNEL_COUNT, SPI_CHANNEL_RESULT, SPI_CONFIG_PTR,
    SPI_EB_CHANNEL_BUFFER, SPI_EB_CHANNEL_COUNT, SPI_GENERAL_CONFIG, SPI_GLOBAL_STATUS,
    SPI_HW_UNIT_STATES, SPI_IB_CHANNEL_COUNT, SPI_IB_LENGTH, SPI_IB_RX_BUFFER, SPI_IB_TX_BUFFER,
    SPI_INITIALED, SPI_IS_ERROR, SPI_JOB_COUNT, SPI_JOBS_RESULTS, SPI_NUMBER_OF_HW_UNITS,
    SPI_SEQUENCE_COUNT, SPI_SEQUENCE_QUEUE, SPI_SEQUENCES_RESULTS,
};
use crate::mcal::dio::dio_writechannel;
use crate::mcal::dio_type::Dio_ChannelType;
use crate::mcal::spi::spi_internal::{
    spi_mainfunction_master, spi_master_is_complete, spi_master_reset,
    spi_master_start_to_transfer, spi_master_transfer_byte,
};
use crate::mcal::spi::spi_internal_type::SPIClockPolarityType;
use crate::mcal::spi::spi_type::{
    Spi_AsyncByteState, Spi_AsyncModeType, Spi_AsyncRuntime, Spi_BufferChannelType, Spi_BufferType,
    Spi_ChannelConfigType, Spi_ChannelResultType, Spi_ChannelType, Spi_ConfigType,
    Spi_GeneralConfigType, Spi_HWUnitType, Spi_HwUnitConfig, Spi_HwUnitStateType,
    Spi_InitStatusType, Spi_JobConfigType, Spi_JobResultType, Spi_JobType, Spi_ReturnType,
    Spi_SeqResultType, Spi_SequenceConfigType, Spi_SequenceType, Spi_StatusType,
};
use crate::register::gpio_type::Dio_LevelType;
use crate::register::spi::{
    r_spi_disable_interrupt, r_spi_enable, r_spi_enable_interrupt, r_spi_enable_peripheral_clock,
    r_spi_set_baud_rate, r_spi_set_chip_select, r_spi_set_clock_polarity,
    r_spi_set_data_frame_format, r_spi_set_frame_format, r_spi_set_frame_mode,
    r_spi_set_master_or_slave,
};
use core::{ptr, sync::atomic::Ordering};

fn Spi_SetupHwUnit(hw_unit: &Spi_HwUnitConfig) {
    r_spi_enable_peripheral_clock(hw_unit.spi_number);
    r_spi_set_master_or_slave(hw_unit.spi_number, hw_unit.mode);
    r_spi_set_baud_rate(hw_unit.spi_number, hw_unit.baud_rate_prescaler as u8);
    r_spi_set_data_frame_format(hw_unit.spi_number, hw_unit.data_frame_format);
    r_spi_set_frame_format(hw_unit.spi_number, hw_unit.frame_format);
    r_spi_set_frame_mode(hw_unit.spi_number, hw_unit.frame_mode as u8);
    r_spi_set_chip_select(hw_unit.spi_number, hw_unit.nss_control, hw_unit.mode);

    if hw_unit.clock_polarity == SPIClockPolarityType::SPI_CLOCK_POLARITY_HIGH {
        r_spi_set_clock_polarity(hw_unit.spi_number, 1, hw_unit.clock_phase as u8);
    } else {
        r_spi_set_clock_polarity(hw_unit.spi_number, 0, hw_unit.clock_phase as u8);
    }

    if hw_unit.async_mode == Spi_AsyncModeType::SPI_ASYNC_MODE_INTERRUPT {
        r_spi_enable_interrupt(hw_unit.spi_number);
    } else {
        r_spi_disable_interrupt(hw_unit.spi_number);
    }

    r_spi_enable(hw_unit.spi_number);
}

fn spi_set_default_cs(channel: Dio_ChannelType) {
    dio_writechannel(channel, Dio_LevelType::HIGH);
}
pub fn Spi_Init(config: *const Spi_ConfigType) {
    if config.is_null() {
        return;
    }
    spi_set_default_cs(Dio_ChannelType::OnboardSpiSensorCs);
    spi_set_default_cs(Dio_ChannelType::Mcp2515Cs_1);
    spi_set_default_cs(Dio_ChannelType::Mcp2515Cs_2);
    spi_set_default_cs(Dio_ChannelType::Spi3Cs);

    unsafe {
        SPI_CONFIG_PTR = Some(&*config);
        if let Some(config) = SPI_CONFIG_PTR {
            for hw_unit in config.hw_unit_configs.iter() {
                Spi_SetupHwUnit(hw_unit);
                Spi_SetHwUnitStatus(hw_unit.spi_number, Spi_StatusType::SPI_IDLE);
            }

            for channel in config.channel_configs.iter() {
                Spi_SetChannelResult(channel.channel_id, Spi_ChannelResultType::SPI_CH_OK);
            }

            for job in config.job_configs.iter() {
                Spi_SetJobResult(job.job_id, Spi_JobResultType::SPI_JOB_OK);
            }

            for sequence in config.sequence_configs.iter() {
                Spi_SetSequenceResult(sequence.sequence_id, Spi_SeqResultType::SPI_SEQ_OK);
            }

            Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
            SPI_ASYNC_MODE = Some(Spi_AsyncModeType::SPI_ASYNC_MODE_POLLING);
            Spi_SetError(false);
            SPI_INITIALED = Spi_InitStatusType::SPI_INIT;
        }
    }
}

fn Spi_SetGlobalStatus(status: Spi_StatusType) {
    unsafe {
        SPI_GLOBAL_STATUS = status;
    }
}
fn Spi_CheckInit() -> bool {
    unsafe { SPI_INITIALED == Spi_InitStatusType::SPI_INIT }
}
fn Spi_GetConfig() -> Option<&'static Spi_ConfigType> {
    unsafe { SPI_CONFIG_PTR }
}
fn Spi_GetHwUnitConfig(hw_unit: Spi_HWUnitType) -> Option<&'static Spi_HwUnitConfig> {
    if let Some(config) = Spi_GetConfig() {
        for hw_unit_config in config.hw_unit_configs.iter() {
            if hw_unit_config.spi_number == hw_unit {
                return Some(hw_unit_config);
            }
        }
    }
    None
}
fn Spi_GetChannelConfig(channel: Spi_ChannelType) -> Option<&'static Spi_ChannelConfigType> {
    if let Some(config) = Spi_GetConfig() {
        for channel_config in config.channel_configs.iter() {
            if channel_config.channel_id == channel {
                return Some(channel_config);
            }
        }
    }
    None
}
fn Spi_GetJobConfig(job: u8) -> Option<&'static Spi_JobConfigType> {
    if let Some(config) = Spi_GetConfig() {
        for job_config in config.job_configs.iter() {
            if job_config.job_id == job {
                return Some(job_config);
            }
        }
    }
    None
}

fn Spi_GetSequenceConfig(sequence: Spi_SequenceType) -> Option<&'static Spi_SequenceConfigType> {
    if let Some(config) = Spi_GetConfig() {
        for sequence_config in config.sequence_configs.iter() {
            if sequence_config.sequence_id == sequence {
                return Some(sequence_config);
            }
        }
    }
    None
}

pub fn Spi_GetJobResult(job: u8) -> Option<Spi_JobResultType> {
    if job as usize >= SPI_JOB_COUNT {
        return None;
    }

    unsafe {
        let status = SPI_JOBS_RESULTS[job as usize].load(Ordering::SeqCst);
        match status {
            x if x == Spi_JobResultType::SPI_JOB_OK as u8 => Some(Spi_JobResultType::SPI_JOB_OK),
            x if x == Spi_JobResultType::SPI_JOB_PENDING as u8 => {
                Some(Spi_JobResultType::SPI_JOB_PENDING)
            }
            x if x == Spi_JobResultType::SPI_JOB_FAILED as u8 => {
                Some(Spi_JobResultType::SPI_JOB_FAILED)
            }
            x if x == Spi_JobResultType::SPI_JOB_QUEUED as u8 => {
                Some(Spi_JobResultType::SPI_JOB_QUEUED)
            }
            _ => None, // Unknown status
        }
    }
}
pub fn Spi_GetChannelResult(channel: Spi_ChannelType) -> Option<Spi_ChannelResultType> {
    if channel as usize >= SPI_CHANNEL_COUNT {
        return None;
    }

    unsafe {
        let status = SPI_CHANNEL_RESULT[channel as usize].load(Ordering::SeqCst);
        match status {
            x if x == Spi_ChannelResultType::SPI_CH_OK as u8 => {
                Some(Spi_ChannelResultType::SPI_CH_OK)
            }
            x if x == Spi_ChannelResultType::SPI_CH_PENDING as u8 => {
                Some(Spi_ChannelResultType::SPI_CH_PENDING)
            }
            x if x == Spi_ChannelResultType::SPI_CH_FAILED as u8 => {
                Some(Spi_ChannelResultType::SPI_CH_FAILED)
            }
            _ => None, // Unknown status
        }
    }
}

pub fn Spi_GetSequenceResult(sequence: u8) -> Option<Spi_SeqResultType> {
    if sequence as usize >= SPI_SEQUENCE_COUNT {
        return None;
    }

    unsafe {
        let status = SPI_SEQUENCES_RESULTS[sequence as usize].load(Ordering::SeqCst);
        match status {
            x if x == Spi_SeqResultType::SPI_SEQ_OK as u8 => Some(Spi_SeqResultType::SPI_SEQ_OK),
            x if x == Spi_SeqResultType::SPI_SEQ_PENDING as u8 => {
                Some(Spi_SeqResultType::SPI_SEQ_PENDING)
            }
            x if x == Spi_SeqResultType::SPI_SEQ_FAILED as u8 => {
                Some(Spi_SeqResultType::SPI_SEQ_FAILED)
            }
            x if x == Spi_SeqResultType::SPI_SEQ_CANCELLED as u8 => {
                Some(Spi_SeqResultType::SPI_SEQ_CANCELLED)
            }
            _ => None, // Unknown status
        }
    }
}

fn Spi_SetChannelResult(channel: Spi_ChannelType, result: Spi_ChannelResultType) {
    if channel as usize >= SPI_CHANNEL_COUNT {
        return;
    }

    unsafe {
        SPI_CHANNEL_RESULT[channel as usize].store(result as u8, Ordering::SeqCst);
    }
}
fn Spi_SetJobResult(job: u8, result: Spi_JobResultType) {
    if job as usize >= SPI_JOB_COUNT {
        return;
    }

    unsafe {
        SPI_JOBS_RESULTS[job as usize].store(result as u8, Ordering::SeqCst);
    }
}
fn Spi_SetSequenceResult(sequence: u8, result: Spi_SeqResultType) {
    if sequence as usize >= SPI_SEQUENCE_COUNT {
        return;
    }

    unsafe {
        SPI_SEQUENCES_RESULTS[sequence as usize].store(result as u8, Ordering::SeqCst);
    }
}
pub fn Spi_GetHwUnitStatus(hw_unit: Spi_HWUnitType) -> Option<Spi_StatusType> {
    if Spi_CheckInit() == false {
        return None;
    }
    unsafe {
        if hw_unit as usize >= SPI_NUMBER_OF_HW_UNITS {
            return None;
        }
        let state = &SPI_HW_UNIT_STATES[hw_unit as usize];
        Some(state.status)
    }
}
fn Spi_SetHwUnitStatus(hw_unit: Spi_HWUnitType, status: Spi_StatusType) {
    if Spi_CheckInit() == false {
        return;
    }
    unsafe {
        if hw_unit as usize >= SPI_NUMBER_OF_HW_UNITS {
            return;
        }
        let state = &mut SPI_HW_UNIT_STATES[hw_unit as usize];
        state.status = status;
    }
}

fn Spi_SetHwUnitRuntime(
    hwunit: Spi_HWUnitType,
    status: Spi_StatusType,
    current_channel: Option<Spi_ChannelType>,
    current_job: Option<Spi_JobType>,
    current_sequence: Option<Spi_SequenceType>,
) {
    if Spi_CheckInit() == false {
        return;
    }
    unsafe {
        if hwunit as usize >= SPI_NUMBER_OF_HW_UNITS {
            return;
        }
        let state = &mut SPI_HW_UNIT_STATES[hwunit as usize];
        state.status = status;
        state.current_channel = current_channel;
        state.current_job = current_job;
        state.current_sequence = current_sequence;
    }
}
fn Spi_GetHwUnitRuntime(hwunit: Spi_HWUnitType) -> Option<Spi_HwUnitStateType> {
    if Spi_CheckInit() == false {
        return None;
    }
    unsafe {
        if hwunit as usize >= SPI_NUMBER_OF_HW_UNITS {
            return None;
        }
        let state = &SPI_HW_UNIT_STATES[hwunit as usize];
        Some(*state)
    }
}
fn Spi_SetError(is_error: bool) {
    SPI_IS_ERROR.store(is_error, Ordering::SeqCst);
}
pub fn Spi_GetStatus() -> Spi_StatusType {
    if !Spi_CheckInit() {
        return Spi_StatusType::SPI_UNINIT;
    }
    unsafe { SPI_GLOBAL_STATUS }
}

pub fn Spi_SetupEB(
    channel: Spi_ChannelType,
    data_src_ptr: *const u8,
    data_dest_ptr: *mut u8,
    length: u16,
) -> Spi_ReturnType {
    if !Spi_CheckInit() {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    if let Some(channel_cfg) = Spi_GetChannelConfig(channel) {
        let buffer_type = channel_cfg.channel_type;

        if buffer_type != Spi_BufferChannelType::SPI_EB {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        if length != channel_cfg.data_length || length == 0 {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        if data_src_ptr.is_null() && data_dest_ptr.is_null() {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        let buffer = Spi_BufferType {
            src_ptr: data_src_ptr,
            dest_ptr: data_dest_ptr,
            length: length,
        };
        unsafe {
            let eb_buffers = ptr::addr_of_mut!(SPI_EB_CHANNEL_BUFFER);
            for index in 0..SPI_EB_CHANNEL_COUNT {
                let eb_channel = ptr::addr_of_mut!((*eb_buffers)[index]);
                if (*eb_channel).channel_id == channel {
                    (*eb_channel).buffer = buffer;
                    return Spi_ReturnType::SPI_E_OK;
                }
            }
            Spi_ReturnType::SPI_E_NOT_OK
        }
    } else {
        Spi_ReturnType::SPI_E_NOT_OK
    }
}

pub fn Spi_GetEBBuffer(channel: Spi_ChannelType) -> Option<Spi_BufferType> {
    if !Spi_CheckInit() {
        return None;
    }
    if let Some(channel_cfg) = Spi_GetChannelConfig(channel) {
        let buffer_type = channel_cfg.channel_type;

        if buffer_type != Spi_BufferChannelType::SPI_EB {
            return None;
        }
        unsafe {
            let eb_buffers = ptr::addr_of_mut!(SPI_EB_CHANNEL_BUFFER);
            for index in 0..SPI_EB_CHANNEL_COUNT {
                let eb_channel = ptr::addr_of_mut!((*eb_buffers)[index]);
                if (*eb_channel).channel_id == channel {
                    return Some((*eb_channel).buffer);
                }
            }
            None
        }
    } else {
        None
    }
}
pub fn Spi_WriteIB(channel: Spi_ChannelType, data: &[u8]) -> Spi_ReturnType {
    if !Spi_CheckInit() {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if let Some(channel_cfg) = Spi_GetChannelConfig(channel) {
        let buffer_type = channel_cfg.channel_type;

        if buffer_type != Spi_BufferChannelType::SPI_IB {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        if data.len() != channel_cfg.data_length as usize || data.len() == 0 {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        unsafe {
            let ib_buffer_index = match channel_cfg.ib_buffer_index {
                Some(index) => index,
                None => return Spi_ReturnType::SPI_E_NOT_OK,
            };
            if ib_buffer_index >= SPI_IB_CHANNEL_COUNT {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            for i in 0..data.len() {
                SPI_IB_TX_BUFFER[ib_buffer_index as usize][i].store(data[i], Ordering::SeqCst);
            }
            SPI_IB_LENGTH[ib_buffer_index as usize].store(data.len() as u8, Ordering::SeqCst);
        }
        Spi_ReturnType::SPI_E_OK
    } else {
        Spi_ReturnType::SPI_E_NOT_OK
    }
}
pub fn Spi_ReadIB(channel: Spi_ChannelType, data: &mut [u8]) -> Spi_ReturnType {
    if !Spi_CheckInit() {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if let Some(channel_cfg) = Spi_GetChannelConfig(channel) {
        let buffer_type = channel_cfg.channel_type;

        if buffer_type != Spi_BufferChannelType::SPI_IB {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        unsafe {
            let ib_buffer_index = match channel_cfg.ib_buffer_index {
                Some(index) => index,
                None => return Spi_ReturnType::SPI_E_NOT_OK,
            };
            if ib_buffer_index >= SPI_IB_CHANNEL_COUNT {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            let length = SPI_IB_LENGTH[ib_buffer_index as usize].load(Ordering::SeqCst) as usize;
            if data.len() < length || length == 0 {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            for i in 0..length {
                data[i] = SPI_IB_RX_BUFFER[ib_buffer_index as usize][i].load(Ordering::SeqCst);
            }
        }
        Spi_ReturnType::SPI_E_OK
    } else {
        Spi_ReturnType::SPI_E_NOT_OK
    }
}

fn Spi_ActivateCS(channel: Dio_ChannelType, active_level: Dio_LevelType) {
    dio_writechannel(channel, active_level);
}
fn Spi_DeactivateCS(channel: Dio_ChannelType, active_level: Dio_LevelType) {
    let inactive_level = if active_level == Dio_LevelType::HIGH {
        Dio_LevelType::LOW
    } else {
        Dio_LevelType::HIGH
    };
    dio_writechannel(channel, inactive_level);
}
fn Spi_FailSequence(sequence: Spi_SequenceType) {
    Spi_SetSequenceResult(sequence, Spi_SeqResultType::SPI_SEQ_FAILED);
    Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
    Spi_SetError(true);
}

fn Spi_FailJobWithCs(
    sequence: Spi_SequenceType,
    job: Spi_JobType,
    cs_channel: Option<Dio_ChannelType>,
    cs_active_level: Dio_LevelType,
) {
    if let Some(channel) = cs_channel {
        Spi_DeactivateCS(channel, cs_active_level);
    }

    Spi_SetJobResult(job, Spi_JobResultType::SPI_JOB_FAILED);
    Spi_SetSequenceResult(sequence, Spi_SeqResultType::SPI_SEQ_FAILED);
    Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
    Spi_SetError(true);
}

fn Spi_FailChannelJobWithCs(
    sequence: Spi_SequenceType,
    job: Spi_JobType,
    channel: Spi_ChannelType,
    cs_channel: Option<Dio_ChannelType>,
    cs_active_level: Dio_LevelType,
) {
    if let Some(channel) = cs_channel {
        Spi_DeactivateCS(channel, cs_active_level);
    }

    Spi_SetChannelResult(channel, Spi_ChannelResultType::SPI_CH_FAILED);
    Spi_SetJobResult(job, Spi_JobResultType::SPI_JOB_FAILED);
    Spi_SetSequenceResult(sequence, Spi_SeqResultType::SPI_SEQ_FAILED);
    Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
    Spi_SetError(true);
}

fn Spi_SyncTransmitEBChannel(
    channel: Spi_ChannelType,
    channel_cfg: &Spi_ChannelConfigType,
    hw_unit: Spi_HWUnitType,
) -> Spi_ReturnType {
    let buffer = match Spi_GetEBBuffer(channel) {
        Some(buf) => buf,
        None => return Spi_ReturnType::SPI_E_NOT_OK,
    };
    if buffer.length == 0 {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    for index in 0..buffer.length as usize {
        let tx_data = if !buffer.src_ptr.is_null() {
            unsafe { *buffer.src_ptr.add(index) }
        } else {
            channel_cfg.default_data as u8
        };
        let mut rx_data = 0;
        if spi_master_transfer_byte(hw_unit, tx_data, &mut rx_data) != Spi_ReturnType::SPI_E_OK {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        if !buffer.dest_ptr.is_null() {
            unsafe {
                *buffer.dest_ptr.add(index) = rx_data;
            }
        }
    }

    Spi_ReturnType::SPI_E_OK
}

fn Spi_SyncTransmitIBChannel(
    channel_cfg: &Spi_ChannelConfigType,
    hw_unit: Spi_HWUnitType,
) -> Spi_ReturnType {
    let ib_buffer_index = match channel_cfg.ib_buffer_index {
        Some(index) => index,
        None => return Spi_ReturnType::SPI_E_NOT_OK,
    };
    if ib_buffer_index >= SPI_IB_CHANNEL_COUNT {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    let length = SPI_IB_LENGTH[ib_buffer_index].load(Ordering::SeqCst) as usize;
    if length == 0 {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    unsafe {
        for index in 0..length {
            let tx_data = SPI_IB_TX_BUFFER[ib_buffer_index][index].load(Ordering::SeqCst);
            let mut rx_data = 0;
            if spi_master_transfer_byte(hw_unit, tx_data, &mut rx_data) != Spi_ReturnType::SPI_E_OK
            {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            SPI_IB_RX_BUFFER[ib_buffer_index][index].store(rx_data, Ordering::SeqCst);
        }
    }

    Spi_ReturnType::SPI_E_OK
}

fn Spi_SyncTransmitChannel(
    channel: Spi_ChannelType,
    channel_cfg: &Spi_ChannelConfigType,
    hw_unit: Spi_HWUnitType,
) -> Spi_ReturnType {
    match channel_cfg.channel_type {
        Spi_BufferChannelType::SPI_EB => Spi_SyncTransmitEBChannel(channel, channel_cfg, hw_unit),
        Spi_BufferChannelType::SPI_IB => Spi_SyncTransmitIBChannel(channel_cfg, hw_unit),
    }
}
// Spi_SyncTransmit
pub fn Spi_SyncTransmit(Sequence: Spi_SequenceType) -> Spi_ReturnType {
    let sequence_cfg = match Spi_GetSequenceConfig(Sequence) {
        Some(cfg) => cfg,
        None => return Spi_ReturnType::SPI_E_NOT_OK,
    };

    let global_status = Spi_GetStatus();
    if global_status != Spi_StatusType::SPI_IDLE {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    Spi_SetSequenceResult(Sequence, Spi_SeqResultType::SPI_SEQ_PENDING);
    Spi_SetGlobalStatus(Spi_StatusType::SPI_BUSY);
    Spi_SetError(false);

    for job_id in sequence_cfg.job_refs.iter() {
        let job_cfg = match Spi_GetJobConfig(*job_id) {
            Some(cfg) => cfg,
            None => {
                Spi_FailSequence(Sequence);
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
        };

        Spi_SetJobResult(*job_id, Spi_JobResultType::SPI_JOB_PENDING);

        if let Some(cs_channel) = job_cfg.cs_channel {
            Spi_ActivateCS(cs_channel, job_cfg.cs_active_level);
        }

        for channel_id in job_cfg.channel_refs.iter() {
            let channel_cfg = match Spi_GetChannelConfig(*channel_id) {
                Some(cfg) => cfg,
                None => {
                    Spi_FailJobWithCs(
                        Sequence,
                        *job_id,
                        job_cfg.cs_channel,
                        job_cfg.cs_active_level,
                    );
                    return Spi_ReturnType::SPI_E_NOT_OK;
                }
            };

            Spi_SetChannelResult(*channel_id, Spi_ChannelResultType::SPI_CH_PENDING);
            Spi_SetHwUnitRuntime(
                job_cfg.hw_unit_ref,
                Spi_StatusType::SPI_BUSY,
                Some(*channel_id),
                Some(*job_id),
                Some(Sequence),
            );

            if Spi_SyncTransmitChannel(*channel_id, channel_cfg, job_cfg.hw_unit_ref)
                != Spi_ReturnType::SPI_E_OK
            {
                Spi_FailChannelJobWithCs(
                    Sequence,
                    *job_id,
                    *channel_id,
                    job_cfg.cs_channel,
                    job_cfg.cs_active_level,
                );
                Spi_SetHwUnitStatus(job_cfg.hw_unit_ref, Spi_StatusType::SPI_IDLE);
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            Spi_SetChannelResult(*channel_id, Spi_ChannelResultType::SPI_CH_OK);
            Spi_SetHwUnitStatus(job_cfg.hw_unit_ref, Spi_StatusType::SPI_IDLE);
        }
        if let Some(job_notification) = job_cfg.job_notification {
            job_notification();
        }
        Spi_SetJobResult(*job_id, Spi_JobResultType::SPI_JOB_OK);

        if let Some(cs_channel) = job_cfg.cs_channel {
            Spi_DeactivateCS(cs_channel, job_cfg.cs_active_level);
        }
    }
    if let Some(sequence_notification) = sequence_cfg.sequence_notification {
        sequence_notification();
    }
    Spi_SetSequenceResult(Sequence, Spi_SeqResultType::SPI_SEQ_OK);
    Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
    Spi_ReturnType::SPI_E_OK
}

fn Spi_ValidateMoveCounterLimit(sequence: Spi_SequenceType) -> Spi_ReturnType {
    if let Some(sequence_cfg) = Spi_GetSequenceConfig(sequence) {
        let mut total_length: u16 = 0;
        for job_id in sequence_cfg.job_refs.iter() {
            if let Some(job_cfg) = Spi_GetJobConfig(*job_id) {
                for channel_id in job_cfg.channel_refs.iter() {
                    if let Some(channel_cfg) = Spi_GetChannelConfig(*channel_id) {
                        total_length += channel_cfg.data_length as u16;
                    }
                }
            }
        }
        unsafe {
            let move_counter_limit = SPI_ASYNC_RUNTIME[sequence as usize].move_counter_limit;
            if total_length <= move_counter_limit {
                return Spi_ReturnType::SPI_E_OK;
            } else {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
        }
    }
    Spi_ReturnType::SPI_E_NOT_OK
}
fn Spi_InsertSequenceToQueue(sequence: Spi_SequenceType) -> Spi_ReturnType {
    if SPI_SEQUENCE_COUNT == 0 {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    unsafe {
        for index in 0..SPI_SEQUENCE_COUNT {
            if SPI_SEQUENCE_QUEUE[index].sequence_id == sequence {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
        }

        for index in 0..SPI_SEQUENCE_COUNT {
            if SPI_SEQUENCE_QUEUE[index].sequence_id == 0xff {
                SPI_SEQUENCE_QUEUE[index].sequence_id = sequence;
                return Spi_ReturnType::SPI_E_OK;
            }
        }
    }

    Spi_ReturnType::SPI_E_NOT_OK
}
fn Spi_RemoveSequenceFromQueue(sequence: Spi_SequenceType) -> Spi_ReturnType {
    unsafe {
        for index in 0..SPI_SEQUENCE_COUNT {
            if SPI_SEQUENCE_QUEUE[index].sequence_id == sequence {
                SPI_SEQUENCE_QUEUE[index].sequence_id = 0xff;
                return Spi_ReturnType::SPI_E_OK;
            }
        }
    }
    Spi_ReturnType::SPI_E_NOT_OK
}

fn Spi_GetSequenceFromQueue() -> Option<usize> {
    let highest_priority_sequence = Spi_FindHighestPriorityQueuedSequence(None)?;
    unsafe {
        for index in 0..SPI_SEQUENCE_COUNT {
            if SPI_SEQUENCE_QUEUE[index].sequence_id == highest_priority_sequence.0 {
                return Some(index);
            }
        }
    }
    None
}
// Spi_ASyncTransmit
pub fn Spi_ASyncTransmit(Sequence: Spi_SequenceType) -> Spi_ReturnType {
    if !Spi_CheckInit() {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if Sequence as usize >= SPI_SEQUENCE_COUNT {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if Spi_GetStatus() == Spi_StatusType::SPI_UNINIT {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    let sequence_rs = Spi_GetSequenceResult(Sequence);
    if sequence_rs != Some(Spi_SeqResultType::SPI_SEQ_OK) {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    let sequence_cfg = match Spi_GetSequenceConfig(Sequence) {
        Some(cfg) => cfg,
        None => return Spi_ReturnType::SPI_E_NOT_OK,
    };
    if Spi_ValidateMoveCounterLimit(Sequence) != Spi_ReturnType::SPI_E_OK {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    if Spi_InsertSequenceToQueue(Sequence) != Spi_ReturnType::SPI_E_OK {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    // Set sequence result to pending and global status to busy
    Spi_SetSequenceResult(Sequence, Spi_SeqResultType::SPI_SEQ_PENDING);
    Spi_SetGlobalStatus(Spi_StatusType::SPI_BUSY);

    // Set all jobs to queued status
    for job_id in sequence_cfg.job_refs.iter() {
        Spi_SetJobResult(*job_id, Spi_JobResultType::SPI_JOB_QUEUED);
    }
    return Spi_ReturnType::SPI_E_OK;
}
fn Spi_GetSequenceRuntime(sequence: Spi_SequenceType) -> Option<&'static mut Spi_AsyncRuntime> {
    if !Spi_CheckInit() {
        return None;
    }
    if sequence as usize >= SPI_SEQUENCE_COUNT {
        return None;
    }
    unsafe { Some(&mut SPI_ASYNC_RUNTIME[sequence as usize]) }
}
pub fn Spi_GetActiveSequence() -> Option<Spi_SequenceType> {
    if !Spi_CheckInit() {
        return None;
    }
    unsafe {
        for index in 0..SPI_SEQUENCE_COUNT {
            if SPI_ASYNC_RUNTIME[index].active_sequence.is_some() {
                return SPI_ASYNC_RUNTIME[index].active_sequence;
            }
        }
    }
    None
}

fn Spi_GetCurrTxByte(channel: Spi_ChannelType, byte_index: usize, is_eb: bool) -> Option<u8> {
    if !Spi_CheckInit() {
        return None;
    }
    if let Some(channel_cfg) = Spi_GetChannelConfig(channel) {
        let buffer_type = channel_cfg.channel_type;

        if is_eb && buffer_type != Spi_BufferChannelType::SPI_EB {
            return None;
        }
        if !is_eb && buffer_type != Spi_BufferChannelType::SPI_IB {
            return None;
        }

        if is_eb {
            let buffer = match Spi_GetEBBuffer(channel) {
                Some(buf) => buf,
                None => return None,
            };
            if byte_index >= buffer.length as usize {
                return None;
            }
            if !buffer.src_ptr.is_null() {
                unsafe { Some(*buffer.src_ptr.add(byte_index)) }
            } else {
                Some(channel_cfg.default_data as u8)
            }
        } else {
            unsafe {
                let ib_buffer_index = match channel_cfg.ib_buffer_index {
                    Some(index) => index,
                    None => return None,
                };
                if ib_buffer_index >= SPI_IB_CHANNEL_COUNT {
                    return None;
                }
                let length =
                    SPI_IB_LENGTH[ib_buffer_index as usize].load(Ordering::SeqCst) as usize;
                if byte_index >= length {
                    return None;
                }
                Some(SPI_IB_TX_BUFFER[ib_buffer_index as usize][byte_index].load(Ordering::SeqCst))
            }
        }
    } else {
        None
    }
}

fn Spi_GetCurrentChannelLength(channel: Spi_ChannelType) -> Option<usize> {
    let channel_cfg = Spi_GetChannelConfig(channel)?;
    match channel_cfg.channel_type {
        Spi_BufferChannelType::SPI_EB => {
            let buffer = Spi_GetEBBuffer(channel)?;
            if buffer.length == 0 {
                None
            } else {
                Some(buffer.length as usize)
            }
        }
        Spi_BufferChannelType::SPI_IB => {
            let ib_buffer_index = channel_cfg.ib_buffer_index?;
            if ib_buffer_index >= SPI_IB_CHANNEL_COUNT {
                return None;
            }
            let length = SPI_IB_LENGTH[ib_buffer_index].load(Ordering::SeqCst) as usize;
            if length == 0 { None } else { Some(length) }
        }
    }
}

fn Spi_SaveCurrRxByte(channel: Spi_ChannelType, byte_index: usize, rx_data: u8) -> Spi_ReturnType {
    let channel_cfg = match Spi_GetChannelConfig(channel) {
        Some(cfg) => cfg,
        None => return Spi_ReturnType::SPI_E_NOT_OK,
    };

    match channel_cfg.channel_type {
        Spi_BufferChannelType::SPI_EB => {
            let buffer = match Spi_GetEBBuffer(channel) {
                Some(buf) => buf,
                None => return Spi_ReturnType::SPI_E_NOT_OK,
            };
            if byte_index >= buffer.length as usize {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            if !buffer.dest_ptr.is_null() {
                unsafe {
                    *buffer.dest_ptr.add(byte_index) = rx_data;
                }
            }
            Spi_ReturnType::SPI_E_OK
        }
        Spi_BufferChannelType::SPI_IB => {
            let ib_buffer_index = match channel_cfg.ib_buffer_index {
                Some(index) => index,
                None => return Spi_ReturnType::SPI_E_NOT_OK,
            };
            if ib_buffer_index >= SPI_IB_CHANNEL_COUNT {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            let length = SPI_IB_LENGTH[ib_buffer_index].load(Ordering::SeqCst) as usize;
            if byte_index >= length {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            unsafe {
                SPI_IB_RX_BUFFER[ib_buffer_index][byte_index].store(rx_data, Ordering::SeqCst);
            }
            Spi_ReturnType::SPI_E_OK
        }
    }
}

fn Spi_FailActiveAsyncTransfer(
    sequence: Spi_SequenceType,
    job: Spi_JobType,
    channel: Spi_ChannelType,
    job_cfg: &Spi_JobConfigType,
) {
    Spi_FailChannelJobWithCs(
        sequence,
        job,
        channel,
        job_cfg.cs_channel,
        job_cfg.cs_active_level,
    );
    Spi_SetHwUnitStatus(job_cfg.hw_unit_ref, Spi_StatusType::SPI_IDLE);
    spi_master_reset(job_cfg.hw_unit_ref);
    Spi_ResetSequenceRuntime(sequence);
    Spi_RemoveSequenceFromQueue(sequence);
    if Spi_GetSequenceFromQueue().is_some() {
        Spi_SetGlobalStatus(Spi_StatusType::SPI_BUSY);
    } else {
        Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
    }
}
fn Spi_StartNextAsyncSequence() {
    let sequence_index = match Spi_GetSequenceFromQueue() {
        Some(index) => index,
        None => {
            Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
            return;
        }
    };
    let sequence_id = unsafe { SPI_SEQUENCE_QUEUE[sequence_index].sequence_id };
    let sequence_runtime = match Spi_GetSequenceRuntime(sequence_id) {
        Some(runtime) => runtime,
        None => return,
    };
    sequence_runtime.active_sequence = Some(sequence_id);
    sequence_runtime.byte_state = Spi_AsyncByteState::SPI_BYTE_IDLE;
    sequence_runtime.wait_counter = 0;
    Spi_SetSequenceResult(sequence_id, Spi_SeqResultType::SPI_SEQ_PENDING);
}

fn Spi_FinishAsyncSequence(sequence: Spi_SequenceType, sequence_cfg: &Spi_SequenceConfigType) {
    Spi_SetSequenceResult(sequence, Spi_SeqResultType::SPI_SEQ_OK);
    if sequence_cfg.sequence_notification.is_some() {
        sequence_cfg.sequence_notification.unwrap()();
    }
    Spi_RemoveSequenceFromQueue(sequence);
    Spi_ResetSequenceRuntime(sequence);
    if let Some(sequence_notification) = sequence_cfg.sequence_notification {
        sequence_notification();
    }
    if Spi_GetSequenceFromQueue().is_some() {
        Spi_SetGlobalStatus(Spi_StatusType::SPI_BUSY);
    } else {
        Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
    }
}

fn Spi_FinishAsyncJob(sequence: Spi_SequenceType, job_cfg: &Spi_JobConfigType, job: Spi_JobType) {
    Spi_SetJobResult(job, Spi_JobResultType::SPI_JOB_OK);
    if let Some(job_notification) = job_cfg.job_notification {
        job_notification();
    }
    if let Some(cs_channel) = job_cfg.cs_channel {
        Spi_DeactivateCS(cs_channel, job_cfg.cs_active_level);
    }
    Spi_SetHwUnitStatus(job_cfg.hw_unit_ref, Spi_StatusType::SPI_IDLE);
    unsafe {
        let runtime = &mut SPI_ASYNC_RUNTIME[sequence as usize];
        runtime.job_index += 1;
        runtime.channel_index = 0;
        runtime.byte_index = 0;
        runtime.byte_state = Spi_AsyncByteState::SPI_BYTE_IDLE;
    }
}
fn Spi_StartAsyncJobIfQueued(job_cfg: &Spi_JobConfigType, job: Spi_JobType) {
    if Spi_GetJobResult(job) == Some(Spi_JobResultType::SPI_JOB_QUEUED) {
        Spi_SetJobResult(job, Spi_JobResultType::SPI_JOB_PENDING);
        if let Some(cs_channel) = job_cfg.cs_channel {
            Spi_ActivateCS(cs_channel, job_cfg.cs_active_level);
        }
    }
}

fn Spi_StartAsyncByte(
    sequence: Spi_SequenceType,
    job: Spi_JobType,
    channel: Spi_ChannelType,
    job_cfg: &Spi_JobConfigType,
    byte_index: usize,
    is_eb: bool,
) -> Spi_ReturnType {
    let tx_byte = match Spi_GetCurrTxByte(channel, byte_index, is_eb) {
        Some(byte) => byte,
        None => {
            Spi_FailActiveAsyncTransfer(sequence, job, channel, job_cfg);
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
    };
    if spi_master_start_to_transfer(job_cfg.hw_unit_ref, tx_byte) != Spi_ReturnType::SPI_E_OK {
        Spi_FailActiveAsyncTransfer(sequence, job, channel, job_cfg);
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    unsafe {
        let runtime = &mut SPI_ASYNC_RUNTIME[sequence as usize];
        runtime.byte_state = Spi_AsyncByteState::SPI_BYTE_STARTED;
        runtime.wait_counter = 0;
    }
    Spi_ReturnType::SPI_E_OK
}

fn Spi_PollAsyncByte(
    sequence: Spi_SequenceType,
    job: Spi_JobType,
    channel: Spi_ChannelType,
    job_cfg: &Spi_JobConfigType,
    byte_index: usize,
) -> Spi_ReturnType {
    let mut rx_data = 0;
    spi_mainfunction_master(job_cfg.hw_unit_ref, &mut rx_data);
    if !spi_master_is_complete(job_cfg.hw_unit_ref) {
        unsafe {
            let runtime = &mut SPI_ASYNC_RUNTIME[sequence as usize];
            runtime.wait_counter += 1;
            if runtime.wait_counter >= runtime.wait_counter_limit {
                Spi_FailActiveAsyncTransfer(sequence, job, channel, job_cfg);
            }
        }
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    if Spi_SaveCurrRxByte(channel, byte_index, rx_data) != Spi_ReturnType::SPI_E_OK {
        Spi_FailActiveAsyncTransfer(sequence, job, channel, job_cfg);
        return Spi_ReturnType::SPI_E_NOT_OK;
    }

    spi_master_reset(job_cfg.hw_unit_ref);
    unsafe {
        let runtime = &mut SPI_ASYNC_RUNTIME[sequence as usize];
        runtime.byte_state = Spi_AsyncByteState::SPI_BYTE_IDLE;
        runtime.rx_byte = rx_data;
        runtime.byte_index += 1;
        runtime.move_counter += 1;
        runtime.wait_counter = 0;
    }
    Spi_ReturnType::SPI_E_OK
}

fn Spi_FinishAsyncChannelIfDone(
    sequence: Spi_SequenceType,
    job_cfg: &Spi_JobConfigType,
    channel: Spi_ChannelType,
) -> bool {
    let channel_length = match Spi_GetCurrentChannelLength(channel) {
        Some(length) => length,
        None => return false,
    };

    unsafe {
        let runtime = &mut SPI_ASYNC_RUNTIME[sequence as usize];
        if runtime.byte_index < channel_length {
            return false;
        }
        runtime.byte_index = 0;
        runtime.channel_index += 1;
    }

    Spi_SetChannelResult(channel, Spi_ChannelResultType::SPI_CH_OK);
    Spi_SetHwUnitStatus(job_cfg.hw_unit_ref, Spi_StatusType::SPI_IDLE);
    true
}

fn Spi_ResetSequenceRuntime(sequence: Spi_SequenceType) {
    if !Spi_CheckInit() {
        return;
    }
    if sequence as usize >= SPI_SEQUENCE_COUNT {
        return;
    }
    unsafe {
        let seq_runtime = &mut SPI_ASYNC_RUNTIME[sequence as usize];
        seq_runtime.active_sequence = None;
        seq_runtime.byte_state = Spi_AsyncByteState::SPI_BYTE_IDLE;
        seq_runtime.job_index = 0;
        seq_runtime.channel_index = 0;
        seq_runtime.byte_index = 0;
        seq_runtime.rx_byte = 0;
        seq_runtime.move_counter = 0;
        seq_runtime.wait_counter = 0;
    }
}

fn Spi_GetNextJobPriority(sequence: Spi_SequenceType) -> Option<u8> {
    let sequence_cfg = match Spi_GetSequenceConfig(sequence) {
        Some(cfg) => cfg,
        None => return None,
    };
    let sequence_runtime = match Spi_GetSequenceRuntime(sequence) {
        Some(runtime) => runtime,
        None => return None,
    };
    if sequence_runtime.job_index >= sequence_cfg.job_refs.len() {
        return None;
    }

    let next_job_id = sequence_cfg.job_refs[sequence_runtime.job_index];
    let next_job_cfg = match Spi_GetJobConfig(next_job_id) {
        Some(cfg) => cfg,
        None => return None,
    };

    Some(next_job_cfg.priority)
}
fn Spi_FindHighestPriorityQueuedSequence(
    skip_sequence: Option<Spi_SequenceType>,
) -> Option<(Spi_SequenceType, u8)> {
    let mut highest_priority_sequence: Option<(Spi_SequenceType, u8)> = None;
    let mut highest_priority: Option<u8> = None;

    unsafe {
        for index in 0..SPI_SEQUENCE_COUNT {
            let sequence_id = SPI_SEQUENCE_QUEUE[index].sequence_id;
            if sequence_id == 0xff || Some(sequence_id) == skip_sequence {
                continue;
            }

            if let Some(job_priority) = Spi_GetNextJobPriority(sequence_id) {
                match highest_priority {
                    Some(current_highest) => {
                        if job_priority > current_highest {
                            highest_priority = Some(job_priority);
                            highest_priority_sequence = Some((sequence_id, job_priority));
                        }
                    }
                    None => {
                        highest_priority = Some(job_priority);
                        highest_priority_sequence = Some((sequence_id, job_priority));
                    }
                }
            }
        }
    }
    highest_priority_sequence
}

fn Spi_SuspendSequence(sequence: Spi_SequenceType) {
    if let Some(sequence_runtime) = Spi_GetSequenceRuntime(sequence) {
        sequence_runtime.active_sequence = None;
        sequence_runtime.byte_state = Spi_AsyncByteState::SPI_BYTE_IDLE;
    }
}

fn Spi_ResumeSequence(sequence: Spi_SequenceType) {
    let sequence_runtime = match Spi_GetSequenceRuntime(sequence) {
        Some(runtime) => runtime,
        None => return,
    };
    sequence_runtime.active_sequence = Some(sequence);
    Spi_SetSequenceResult(sequence, Spi_SeqResultType::SPI_SEQ_PENDING);
}

fn Spi_TrySwitchToHigherPrioritySequence(active_sequence: Spi_SequenceType) -> bool {
    let active_priority = match Spi_GetNextJobPriority(active_sequence) {
        Some(priority) => priority,
        None => return false,
    };

    let (next_sequence, next_priority) =
        match Spi_FindHighestPriorityQueuedSequence(Some(active_sequence)) {
            Some(sequence) => sequence,
            None => return false,
        };

    if next_priority <= active_priority {
        return false;
    }

    Spi_SuspendSequence(active_sequence);
    Spi_ResumeSequence(next_sequence);
    true
}

fn Spi_IsSequenceInterruptible(sequence_cfg: &Spi_SequenceConfigType) -> bool {
    if !sequence_cfg.interruptible {
        return false;
    }

    let general_config = match Spi_GetGeneralConfig() {
        Some(config) => config,
        None => return false,
    };

    general_config.spi_interruptible_seq_allowed
}

pub fn Spi_MainFunction_Handling() {
    if !Spi_CheckInit() {
        return;
    }
    if Spi_GetAsyncMode() != Some(Spi_AsyncModeType::SPI_ASYNC_MODE_POLLING) {
        return;
    }
    if Spi_GetStatus() != Spi_StatusType::SPI_BUSY {
        return;
    }

    if Spi_GetActiveSequence().is_none() {
        Spi_StartNextAsyncSequence();
        return;
    }

    let active_sequence_id = match Spi_GetActiveSequence() {
        Some(seq) => seq,
        None => return,
    };

    let sequence_cfg = match Spi_GetSequenceConfig(active_sequence_id) {
        Some(cfg) => cfg,
        None => {
            Spi_ResetSequenceRuntime(active_sequence_id);
            Spi_RemoveSequenceFromQueue(active_sequence_id);
            return;
        }
    };
    let runtime = match Spi_GetSequenceRuntime(active_sequence_id) {
        Some(rt) => rt,
        None => {
            Spi_ResetSequenceRuntime(active_sequence_id);
            Spi_RemoveSequenceFromQueue(active_sequence_id);
            return;
        }
    };
    let (job_index, channel_index, byte_index, byte_state) = (
        runtime.job_index,
        runtime.channel_index,
        runtime.byte_index,
        runtime.byte_state,
    );

    if job_index >= sequence_cfg.job_refs.len() {
        Spi_FinishAsyncSequence(active_sequence_id, sequence_cfg);
        return;
    }

    let current_job_id = sequence_cfg.job_refs[job_index];
    let job_cfg = match Spi_GetJobConfig(current_job_id) {
        Some(cfg) => cfg,
        None => {
            Spi_FailSequence(active_sequence_id);
            Spi_ResetSequenceRuntime(active_sequence_id);
            Spi_RemoveSequenceFromQueue(active_sequence_id);
            return;
        }
    };

    if channel_index >= job_cfg.channel_refs.len() {
        Spi_FinishAsyncJob(active_sequence_id, job_cfg, current_job_id);
        return;
    }

    Spi_StartAsyncJobIfQueued(job_cfg, current_job_id);

    let current_channel_id = job_cfg.channel_refs[channel_index];
    let channel_cfg = match Spi_GetChannelConfig(current_channel_id) {
        Some(cfg) => cfg,
        None => {
            Spi_FailActiveAsyncTransfer(
                active_sequence_id,
                current_job_id,
                current_channel_id,
                job_cfg,
            );
            return;
        }
    };
    if Spi_GetChannelResult(current_channel_id) != Some(Spi_ChannelResultType::SPI_CH_PENDING) {
        Spi_SetChannelResult(current_channel_id, Spi_ChannelResultType::SPI_CH_PENDING);
    }

    Spi_SetSequenceResult(active_sequence_id, Spi_SeqResultType::SPI_SEQ_PENDING);
    Spi_SetHwUnitRuntime(
        job_cfg.hw_unit_ref,
        Spi_StatusType::SPI_BUSY,
        Some(current_channel_id),
        Some(current_job_id),
        Some(active_sequence_id),
    );

    let is_eb = channel_cfg.channel_type == Spi_BufferChannelType::SPI_EB;
    match byte_state {
        Spi_AsyncByteState::SPI_BYTE_IDLE => {
            let _ = Spi_StartAsyncByte(
                active_sequence_id,
                current_job_id,
                current_channel_id,
                job_cfg,
                byte_index,
                is_eb,
            );
        }
        Spi_AsyncByteState::SPI_BYTE_STARTED => {
            if Spi_PollAsyncByte(
                active_sequence_id,
                current_job_id,
                current_channel_id,
                job_cfg,
                byte_index,
            ) != Spi_ReturnType::SPI_E_OK
            {
                return;
            }

            if !Spi_FinishAsyncChannelIfDone(active_sequence_id, job_cfg, current_channel_id) {
                let runtime_byte_index =
                    unsafe { SPI_ASYNC_RUNTIME[active_sequence_id as usize].byte_index };
                if runtime_byte_index == 0 {
                    // A zero index here means channel length lookup failed after a byte completed.
                    Spi_FailActiveAsyncTransfer(
                        active_sequence_id,
                        current_job_id,
                        current_channel_id,
                        job_cfg,
                    );
                }
                return;
            }

            let channel_index_after =
                unsafe { SPI_ASYNC_RUNTIME[active_sequence_id as usize].channel_index };
            if channel_index_after < job_cfg.channel_refs.len() {
                return;
            }

            Spi_FinishAsyncJob(active_sequence_id, job_cfg, current_job_id);
            let job_index_after =
                unsafe { SPI_ASYNC_RUNTIME[active_sequence_id as usize].job_index };
            if job_index_after < sequence_cfg.job_refs.len() {
                if Spi_IsSequenceInterruptible(sequence_cfg)
                    && Spi_TrySwitchToHigherPrioritySequence(active_sequence_id)
                {
                    return;
                }
                return;
            }

            Spi_FinishAsyncSequence(active_sequence_id, sequence_cfg);
        }
    };
}
pub fn Spi_SetAsyncMode(mode: Spi_AsyncModeType) -> Spi_ReturnType {
    if !Spi_CheckInit() {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if mode != Spi_AsyncModeType::SPI_ASYNC_MODE_POLLING {
        // Only polling mode is supported in this implementation
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    unsafe {
        SPI_ASYNC_MODE = Some(mode);
    }
    Spi_ReturnType::SPI_E_OK
}
fn Spi_GetAsyncMode() -> Option<Spi_AsyncModeType> {
    if !Spi_CheckInit() {
        return None;
    }

    unsafe { SPI_ASYNC_MODE }
}
fn Spi_GetGeneralConfig() -> Option<Spi_GeneralConfigType> {
    Some(SPI_GENERAL_CONFIG)
}
pub fn Spi_Cancel(sequence: Spi_SequenceType) -> Spi_ReturnType {
    if !Spi_CheckInit() {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    if sequence as usize >= SPI_SEQUENCE_COUNT {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    // if spi_cancel_enabled is false, return not ok
    let general_config = match Spi_GetGeneralConfig() {
        Some(cfg) => cfg,
        None => return Spi_ReturnType::SPI_E_NOT_OK,
    };
    if !general_config.spi_cancel_enabled {
        return Spi_ReturnType::SPI_E_NOT_OK;
    }
    //if sequence is not in queue, return not ok
    unsafe {
        let mut found = false;
        for index in 0..SPI_SEQUENCE_COUNT {
            if SPI_SEQUENCE_QUEUE[index].sequence_id == sequence {
                found = true;
                break;
            }
        }
        if !found {
            return Spi_ReturnType::SPI_E_NOT_OK;
        }
        // if byte is started return not ok
        if let Some(runtime) = Spi_GetSequenceRuntime(sequence) {
            let byte_state = runtime.byte_state;
            if byte_state == Spi_AsyncByteState::SPI_BYTE_STARTED {
                return Spi_ReturnType::SPI_E_NOT_OK;
            }
            // if sequence is active and byte is idle, cancel the sequence and reset runtime
            if runtime.active_sequence == Some(sequence)
                && byte_state == Spi_AsyncByteState::SPI_BYTE_IDLE
            {
                Spi_RemoveSequenceFromQueue(sequence);
                Spi_SetSequenceResult(sequence, Spi_SeqResultType::SPI_SEQ_CANCELLED);
                // deactivate CS if any
                if let Some(sequence_cfg) = Spi_GetSequenceConfig(sequence) {
                    if let Some(job_id) = sequence_cfg.job_refs.get(runtime.job_index) {
                        if let Some(job_cfg) = Spi_GetJobConfig(*job_id) {
                            if let Some(cs_channel) = job_cfg.cs_channel {
                                Spi_DeactivateCS(cs_channel, job_cfg.cs_active_level);
                            }
                        }
                    }
                }
                Spi_ResetSequenceRuntime(sequence);
                // set global status to idle if no other sequences are queued
                if Spi_GetSequenceFromQueue().is_none() {
                    Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
                } else {
                    Spi_SetGlobalStatus(Spi_StatusType::SPI_BUSY);
                }
                return Spi_ReturnType::SPI_E_OK;
            }
            // if sequence is queued but not active, remove it from queue and reset runtime
            if runtime.active_sequence != Some(sequence) {
                Spi_RemoveSequenceFromQueue(sequence);
                Spi_ResetSequenceRuntime(sequence);
                Spi_SetSequenceResult(sequence, Spi_SeqResultType::SPI_SEQ_CANCELLED);
                if Spi_GetSequenceFromQueue().is_none() {
                    Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
                } else {
                    Spi_SetGlobalStatus(Spi_StatusType::SPI_BUSY);
                }
                return Spi_ReturnType::SPI_E_OK;
            }
        }
    }
    return Spi_ReturnType::SPI_E_NOT_OK;
}
