#![allow(dead_code)]
#![allow(non_snake_case)]

use crate::mcal::cfg::spi_cfg::{
    SPI_CHANNEL_COUNT, SPI_CHANNEL_RESULT, SPI_CONFIG_PTR, SPI_EB_CHANNEL_BUFFER,
    SPI_EB_CHANNEL_COUNT, SPI_GLOBAL_STATUS, SPI_IB_CHANNEL_COUNT, SPI_IB_LENGTH, SPI_IB_RX_BUFFER,
    SPI_IB_TX_BUFFER, SPI_INITIALED, SPI_IS_ERROR, SPI_JOB_COUNT, SPI_JOBS_RESULTS,
    SPI_SEQUENCE_COUNT, SPI_SEQUENCES_RESULTS,
};
use crate::mcal::dio::dio_writechannel;
use crate::mcal::dio_type::Dio_ChannelType;
use crate::mcal::spi::spi_internal::spi_master_transfer_byte;
use crate::mcal::spi::spi_internal_type::{SPIClockPolarityType, SPIReturnType};
use crate::mcal::spi::spi_type::{
    Spi_AsyncModeType, Spi_BufferChannelType, Spi_BufferType, Spi_ChannelConfigType,
    Spi_ChannelResultType, Spi_ChannelType, Spi_ConfigType, Spi_HWUnitType, Spi_HwUnitConfig,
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

fn spi_setup_hw_unit(hw_unit: &Spi_HwUnitConfig) {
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

    unsafe {
        SPI_CONFIG_PTR = Some(&*config);
        if let Some(config) = SPI_CONFIG_PTR {
            for hw_unit in config.hw_unit_configs.iter() {
                spi_setup_hw_unit(hw_unit);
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

fn Spi_GetJobResult(job: u8) -> Option<Spi_JobResultType> {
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
fn Spi_GetChannelResult(channel: Spi_ChannelType) -> Option<Spi_ChannelResultType> {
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

fn Spi_GetSequenceResult(sequence: u8) -> Option<Spi_SeqResultType> {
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
        if length > channel_cfg.data_length || length == 0 {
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

fn Spi_GetEBBuffer(channel: Spi_ChannelType) -> Option<Spi_BufferType> {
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
        if data.len() > channel_cfg.data_length as usize || data.len() == 0 {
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

fn Spi_CleanAllRunTime() {
    Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
    let config = match Spi_GetConfig() {
        Some(cfg) => cfg,
        None => return,
    };
    for channel in config.channel_configs.iter() {
        Spi_SetChannelResult(channel.channel_id, Spi_ChannelResultType::SPI_CH_OK);
    }
    for job in config.job_configs.iter() {
        Spi_SetJobResult(job.job_id, Spi_JobResultType::SPI_JOB_OK);
    }
    for sequence in config.sequence_configs.iter() {
        Spi_SetSequenceResult(sequence.sequence_id, Spi_SeqResultType::SPI_SEQ_OK);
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

            match channel_cfg.channel_type {
                Spi_BufferChannelType::SPI_EB => {
                    let buffer = match Spi_GetEBBuffer(*channel_id) {
                        Some(buf) => buf,
                        None => {
                            Spi_FailChannelJobWithCs(
                                Sequence,
                                *job_id,
                                *channel_id,
                                job_cfg.cs_channel,
                                job_cfg.cs_active_level,
                            );
                            return Spi_ReturnType::SPI_E_NOT_OK;
                        }
                    };
                    if buffer.length == 0 {
                        Spi_FailChannelJobWithCs(
                            Sequence,
                            *job_id,
                            *channel_id,
                            job_cfg.cs_channel,
                            job_cfg.cs_active_level,
                        );
                        return Spi_ReturnType::SPI_E_NOT_OK;
                    }
                    for i in 0..buffer.length as usize {
                        let tx_data = if !buffer.src_ptr.is_null() {
                            unsafe { *buffer.src_ptr.add(i) }
                        } else {
                            channel_cfg.default_data as u8
                        };
                        let mut rx_data = 0;
                        let result =
                            spi_master_transfer_byte(job_cfg.hw_unit_ref, tx_data, &mut rx_data);
                        if result != SPIReturnType::SPI_E_OK {
                            Spi_FailChannelJobWithCs(
                                Sequence,
                                *job_id,
                                *channel_id,
                                job_cfg.cs_channel,
                                job_cfg.cs_active_level,
                            );
                            return Spi_ReturnType::SPI_E_NOT_OK;
                        }
                        if !buffer.dest_ptr.is_null() {
                            unsafe {
                                *buffer.dest_ptr.add(i) = rx_data;
                            }
                        }
                    }
                }
                Spi_BufferChannelType::SPI_IB => {
                    let ib_buffer_index = match channel_cfg.ib_buffer_index {
                        Some(index) => index,
                        None => {
                            Spi_FailChannelJobWithCs(
                                Sequence,
                                *job_id,
                                *channel_id,
                                job_cfg.cs_channel,
                                job_cfg.cs_active_level,
                            );
                            return Spi_ReturnType::SPI_E_NOT_OK;
                        }
                    };
                    if ib_buffer_index >= SPI_IB_CHANNEL_COUNT {
                        Spi_FailChannelJobWithCs(
                            Sequence,
                            *job_id,
                            *channel_id,
                            job_cfg.cs_channel,
                            job_cfg.cs_active_level,
                        );
                        return Spi_ReturnType::SPI_E_NOT_OK;
                    }
                    let length =
                        SPI_IB_LENGTH[ib_buffer_index as usize].load(Ordering::SeqCst) as usize;
                    if length == 0 {
                        Spi_FailChannelJobWithCs(
                            Sequence,
                            *job_id,
                            *channel_id,
                            job_cfg.cs_channel,
                            job_cfg.cs_active_level,
                        );
                        return Spi_ReturnType::SPI_E_NOT_OK;
                    }

                    unsafe {
                        for i in 0..length {
                            let tx_data = SPI_IB_TX_BUFFER[ib_buffer_index as usize][i]
                                .load(Ordering::SeqCst);
                            let mut rx_data = 0;
                            let result = spi_master_transfer_byte(
                                job_cfg.hw_unit_ref,
                                tx_data,
                                &mut rx_data,
                            );
                            if result != SPIReturnType::SPI_E_OK {
                                Spi_FailChannelJobWithCs(
                                    Sequence,
                                    *job_id,
                                    *channel_id,
                                    job_cfg.cs_channel,
                                    job_cfg.cs_active_level,
                                );
                                return Spi_ReturnType::SPI_E_NOT_OK;
                            }
                            SPI_IB_RX_BUFFER[ib_buffer_index as usize][i]
                                .store(rx_data, Ordering::SeqCst);
                        }
                    }
                }
            };
            Spi_SetChannelResult(*channel_id, Spi_ChannelResultType::SPI_CH_OK);
        }
        Spi_SetJobResult(*job_id, Spi_JobResultType::SPI_JOB_OK);

        if let Some(cs_channel) = job_cfg.cs_channel {
            Spi_DeactivateCS(cs_channel, job_cfg.cs_active_level);
        }
    }

    Spi_SetSequenceResult(Sequence, Spi_SeqResultType::SPI_SEQ_OK);
    Spi_SetGlobalStatus(Spi_StatusType::SPI_IDLE);
    Spi_ReturnType::SPI_E_OK
}
