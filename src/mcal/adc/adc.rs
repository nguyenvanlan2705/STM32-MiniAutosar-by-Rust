#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::mcal::adc_type::{
    Adc_ChannelConfigType, Adc_ChannelType, Adc_ConfigType,
    Adc_GroupConfigType, Adc_HwTriggerSignalType, Adc_ResultAlignmentType, Adc_ReturnType,
    Adc_TriggerSourceType, Adc_GroupType,Adc_ValueGroupType, Adc_StatusType, Adc_GroupAccessModeType,
    Adc_HwUnitType,
};
use crate::mcal::cfg::adc_cfg::{ADC_MAX_CHANNELS_PER_GROUP,
    ADC_GLOBAL_DATA, ADC_HW_UNIT_ACTIVE_GROUP, ADC_INITIALIZED, ADC_CONFIG_PTR};

use crate::mcal::adc::adc_internal::{adc_start_configured_group, adc_abort_active_conversion};
use crate::register::adc::{
    r_adc_enable, r_adc_enable_peripheral_clock, r_adc_set_alignment, r_adc_set_resolution,
    r_adc_set_sample_time, r_adc_set_sequence, r_adc_set_trigger_edge,
    r_adc_set_trigger_source, r_adc_is_conversion_complete, r_adc_read_data
};
fn Adc_GetChannelConfig(
    channel_id: Adc_ChannelType,
) -> Option<Adc_ChannelConfigType> {
   let config_set = match Adc_GetGlobalConfig() {
        Some(config) => config.config_set,
        None => return None,
    };

    let mut index = 0;
    while index < config_set.channels.len() {
        let channel_cfg = &config_set.channels[index];
        if channel_cfg.channel_id == channel_id {
            return Some(*channel_cfg);
        }
        index += 1;
    }
    None
}

fn Adc_GetTriggerEdgeBits(group_config: &Adc_GroupConfigType) -> u8 {
    if group_config.trigger_source == Adc_TriggerSourceType::ADC_TRIGG_SRC_SW {
        return 0;
    }

    match group_config.trigger_edge {
        Adc_HwTriggerSignalType::ADC_TRIGG_EDGE_RISING => 1,
        Adc_HwTriggerSignalType::ADC_TRIGG_EDGE_FALLING => 2,
        Adc_HwTriggerSignalType::ADC_TRIGG_EDGE_BOTH => 3,
    }
}
fn Adc_GetGroupConfig(group: Adc_GroupType) -> Option<&'static Adc_GroupConfigType> {
    let config_set = match Adc_GetGlobalConfig() {
        Some(config) => config.config_set,
        None => return None,
    };

    let mut index = 0;
    while index < config_set.groups.len() {
        let group_config = &config_set.groups[index];
        if group_config.group_id == group {
            return Some(group_config);
        }
        index += 1;
    }
    None
}
fn Adc_GetGroupIndex(group: Adc_GroupType) -> Option<usize> {
    let config = Adc_GetGlobalConfig()?;
    let groups = config.config_set.groups;
    let mut index = 0;
    while index < groups.len() {
        if groups[index].group_id == group {
            return Some(index);
        }
        index += 1;
    }
    None
}
fn Adc_GetHwUnitIndex(hw_unit: Adc_HwUnitType) -> Option<usize> {
    let config = Adc_GetGlobalConfig()?;
    let hw_units = config.config_set.hw_units;
    let mut index = 0;
    while index < hw_units.len() {
        if hw_units[index].hw_unit_id == hw_unit {
            return Some(index);
        }
        index += 1;
    }
    None
}
fn Adc_ConfigureGroup(
    group_config: &Adc_GroupConfigType,
) -> Adc_ReturnType {
    // The current polling backend safely captures one regular conversion.
    // Multi-channel/streaming groups require EOS/DMA or per-rank interrupt handling.
    if group_config.channel_refs.len() != 1
        || group_config.access_mode != Adc_GroupAccessModeType::ADC_ACCESS_MODE_SINGLE
        || group_config.channel_refs.len() > ADC_MAX_CHANNELS_PER_GROUP
    {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }

    let mut sequence: [u8; ADC_MAX_CHANNELS_PER_GROUP] = [0; ADC_MAX_CHANNELS_PER_GROUP];

    let mut index = 0;
    while index < group_config.channel_refs.len() {
        let channel_id = group_config.channel_refs[index];
        let channel_config = match Adc_GetChannelConfig(channel_id) {
            Some(channel_config) => channel_config,
            None => return Adc_ReturnType::ADC_E_NOT_OK,
        };
        r_adc_set_sample_time(channel_config.hw_channel, channel_config.sample_time);
        sequence[index] = channel_config.hw_channel;
        index += 1;
    }
    // Set the sequence for the group
    r_adc_set_sequence(&sequence[..group_config.channel_refs.len()]);

    match group_config.trigger_source {
        Adc_TriggerSourceType::ADC_TRIGG_SRC_SW => {
            r_adc_set_trigger_edge(0);
        }
        Adc_TriggerSourceType::ADC_TRIGG_SRC_HW => {
            r_adc_set_trigger_source(0);
            r_adc_set_trigger_edge(Adc_GetTriggerEdgeBits(group_config));
        }
    }

    Adc_ReturnType::ADC_E_OK
}
fn Adc_GetGlobalConfig() -> Option<&'static Adc_ConfigType> {
    unsafe { ADC_CONFIG_PTR }
}
pub fn Adc_Init(config: *const Adc_ConfigType) -> Adc_ReturnType {
    if config.is_null() {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }
    unsafe {
        ADC_CONFIG_PTR = Some(&*config);
    }
    let adc_config = unsafe { &*config };
    let config_set = adc_config.config_set;

    let mut group_index = 0;
    while group_index < config_set.groups.len() {
        let group = &config_set.groups[group_index];
        let mut group_id_is_unique = true;
        let mut compare_index = group_index + 1;
        while compare_index < config_set.groups.len() {
            if config_set.groups[compare_index].group_id == group.group_id {
                group_id_is_unique = false;
                break;
            }
            compare_index += 1;
        }

        let mut channels_are_valid = true;
        let mut channel_index = 0;
        while channel_index < group.channel_refs.len() {
            if Adc_GetChannelConfig(group.channel_refs[channel_index]).is_none() {
                channels_are_valid = false;
                break;
            }
            channel_index += 1;
        }
        if !group_id_is_unique
            || !channels_are_valid
            || Adc_GetHwUnitIndex(group.hw_unit_ref).is_none()
            || group.channel_refs.len() != 1
            || group.access_mode != Adc_GroupAccessModeType::ADC_ACCESS_MODE_SINGLE
        {
            unsafe { ADC_CONFIG_PTR = None };
            return Adc_ReturnType::ADC_E_NOT_OK;
        }
        group_index += 1;
    }

    r_adc_enable_peripheral_clock();

    let mut hw_index = 0;
    while hw_index < config_set.hw_units.len() {
        let hw_unit_config = &config_set.hw_units[hw_index];
        r_adc_set_resolution(hw_unit_config.resolution);
        r_adc_set_alignment(match hw_unit_config.data_alignment {
            Adc_ResultAlignmentType::ADC_ALIGN_RIGHT => true,
            Adc_ResultAlignmentType::ADC_ALIGN_LEFT => false,
        });
        hw_index += 1;
    }

    r_adc_enable();
    ADC_INITIALIZED.store(true, core::sync::atomic::Ordering::SeqCst);
    Adc_ReturnType::ADC_E_OK
}

fn Adc_CheckInit() -> Adc_ReturnType {
    if !ADC_INITIALIZED.load(core::sync::atomic::Ordering::SeqCst) {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }
    Adc_ReturnType::ADC_E_OK
}
pub fn Adc_GetGroupStatus(group: Adc_GroupType) -> Option<Adc_StatusType> {
    let index = Adc_GetGroupIndex(group)?;
    unsafe { Some(ADC_GLOBAL_DATA[index].grp_status) }
}
fn Adc_SetGroupStatus(group: Adc_GroupType, status: Adc_StatusType) {
    if let Some(index) = Adc_GetGroupIndex(group) {
        unsafe { ADC_GLOBAL_DATA[index].grp_status = status };
    }
}
fn Adc_GetGroupResultBuffer(group: Adc_GroupType) -> Option<*mut Adc_ValueGroupType> {
    let index = Adc_GetGroupIndex(group)?;
    unsafe { ADC_GLOBAL_DATA[index].grp_result_buffer }
}

pub fn Adc_SetupResultBuffer(Group: Adc_GroupType,
    DataBuffer: *mut Adc_ValueGroupType)
-> Adc_ReturnType {
    if Adc_CheckInit() != Adc_ReturnType::ADC_E_OK {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }
    if DataBuffer.is_null() {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }
    let group_index = match Adc_GetGroupIndex(Group) {
        Some(index) => index,
        None => return Adc_ReturnType::ADC_E_NOT_OK,
    };
    if Adc_GetGroupStatus(Group) != Some(Adc_StatusType::ADC_IDLE) {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }
    unsafe {
        ADC_GLOBAL_DATA[group_index].grp_active = Some(Group);
        ADC_GLOBAL_DATA[group_index].grp_result_buffer = Some(DataBuffer);
        if let Some(grp_cfg) = Adc_GetGroupConfig(Group) {
            if grp_cfg.access_mode == Adc_GroupAccessModeType::ADC_ACCESS_MODE_STREAMING {
                ADC_GLOBAL_DATA[group_index].grp_result_buffer_size =
                    grp_cfg.stream_num_samples as usize * grp_cfg.channel_refs.len();
            } else {
                ADC_GLOBAL_DATA[group_index].grp_result_buffer_size = grp_cfg.channel_refs.len();
            }
        }
    }
    Adc_ReturnType::ADC_E_OK
}

pub fn Adc_StartGroupConversion(Group: Adc_GroupType) -> Adc_ReturnType {
    if Adc_CheckInit() != Adc_ReturnType::ADC_E_OK {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }
    let grp_cfg = match Adc_GetGroupConfig(Group) {
        Some(config) => config,
        None => return Adc_ReturnType::ADC_E_NOT_OK,
    };
    if grp_cfg.trigger_source != Adc_TriggerSourceType::ADC_TRIGG_SRC_SW {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }
    if Adc_GetGroupResultBuffer(Group).is_none() {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }

    if !matches!(
        Adc_GetGroupStatus(Group),
        Some(Adc_StatusType::ADC_IDLE)
            | Some(Adc_StatusType::ADC_COMPLETED)
            | Some(Adc_StatusType::ADC_STREAM_COMPLETED)
    ) {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }

    let hw_index = match Adc_GetHwUnitIndex(grp_cfg.hw_unit_ref) {
        Some(index) => index,
        None => return Adc_ReturnType::ADC_E_NOT_OK,
    };
    unsafe {
        if ADC_HW_UNIT_ACTIVE_GROUP[hw_index].is_some() {
            return Adc_ReturnType::ADC_E_NOT_OK;
        }
    }
    if Adc_ConfigureGroup(grp_cfg) != Adc_ReturnType::ADC_E_OK {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }

    unsafe { ADC_HW_UNIT_ACTIVE_GROUP[hw_index] = Some(Group) };
    Adc_SetGroupStatus(Group, Adc_StatusType::ADC_BUSY);
    adc_start_configured_group();
    Adc_ReturnType::ADC_E_OK
}

pub fn Adc_MainFunction_Handling() {
    if Adc_CheckInit() != Adc_ReturnType::ADC_E_OK || !r_adc_is_conversion_complete() {
        return;
    }

    let hw_unit_count = match Adc_GetGlobalConfig() {
        Some(config) => config.config_set.hw_units.len(),
        None => return,
    };
    for hw_index in 0..hw_unit_count {
        let active_group = unsafe { ADC_HW_UNIT_ACTIVE_GROUP[hw_index] };
        let group = match active_group {
            Some(group) => group,
            None => continue,
        };
        let buffer = match Adc_GetGroupResultBuffer(group) {
            Some(buffer) => buffer,
            None => {
                Adc_SetGroupStatus(group, Adc_StatusType::ADC_IDLE);
                unsafe { ADC_HW_UNIT_ACTIVE_GROUP[hw_index] = None };
                return;
            }
        };

        unsafe { core::ptr::write_volatile(buffer, r_adc_read_data()) };
        Adc_SetGroupStatus(group, Adc_StatusType::ADC_COMPLETED);
        unsafe { ADC_HW_UNIT_ACTIVE_GROUP[hw_index] = None };

        if let Some(group_config) = Adc_GetGroupConfig(group) {
            if let Some(notification) = group_config.notification {
                notification();
            }
        }
        return;
    }
}

pub fn Adc_ReadGroup(Group: Adc_GroupType,
    DataBufferPtr: *mut Adc_ValueGroupType)
->Adc_ReturnType{
    if Adc_CheckInit() != Adc_ReturnType::ADC_E_OK{
        return Adc_ReturnType::ADC_E_NOT_OK
    }
    if Adc_GetGroupIndex(Group).is_none() {
        return Adc_ReturnType::ADC_E_NOT_OK;
    }
    if Adc_GetGroupStatus(Group) != Some(Adc_StatusType::ADC_COMPLETED){
        return Adc_ReturnType::ADC_E_NOT_OK
    }
    if DataBufferPtr.is_null() {
        return Adc_ReturnType::ADC_E_NOT_OK
    }
    if let Some(data_ptr) = Adc_GetGroupResultBuffer(Group as u8){
        unsafe{
            let value = core::ptr::read_volatile(data_ptr);
            core::ptr::write_volatile(DataBufferPtr, value);
        }
        Adc_SetGroupStatus(Group, Adc_StatusType::ADC_IDLE);
        return Adc_ReturnType::ADC_E_OK
    }else
    {
        return Adc_ReturnType::ADC_E_NOT_OK
    }
}

pub fn Adc_StopGroupConversion(Group: Adc_GroupType){
    if Adc_CheckInit() != Adc_ReturnType::ADC_E_OK{
        return;
    }
    if Adc_GetGroupIndex(Group).is_none() {
        return;
    }
    let group_cfg = match Adc_GetGroupConfig(Group) {
        Some(config) => config,
        None => return,
    };

    if group_cfg.trigger_source != Adc_TriggerSourceType::ADC_TRIGG_SRC_SW {
        return;
    }
    if Adc_GetGroupStatus(Group) != Some(Adc_StatusType::ADC_BUSY){
        return;
    }

    let hw_index = match Adc_GetHwUnitIndex(group_cfg.hw_unit_ref) {
        Some(index) => index,
        None => return,
    };

    unsafe {
        if ADC_HW_UNIT_ACTIVE_GROUP[hw_index] != Some(Group) {
            return;
        }
        adc_abort_active_conversion();
        ADC_HW_UNIT_ACTIVE_GROUP[hw_index] = None;
    }
    Adc_SetGroupStatus(Group, Adc_StatusType::ADC_IDLE);
}
