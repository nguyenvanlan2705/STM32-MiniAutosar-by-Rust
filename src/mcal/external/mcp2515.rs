#![allow(dead_code)]
use crate::mcal::cfg::mcp2515_cfg::MCP2515_CONFIG_SET;
use crate::mcal::dio::dio_writechannel;
use crate::mcal::external::mcp2515_type::{
    CTRL_MODE_MASK, MCP2515BaudRate, MCP2515ConfigType, MCP2515Instruction, MCP2515Mode,
    MCP2515Register, MCP2515ReturnType, Mcp2515DeviceId,
};
use crate::mcal::spi::spi_internal::{spi_master_transfer_byte, spi_wait_tx_rx_not_busy};
use crate::register::gpio_type::Dio_LevelType;

pub fn mcp2515_get_config(device_id: Mcp2515DeviceId) -> Option<&'static MCP2515ConfigType> {
    for config in MCP2515_CONFIG_SET.configs.iter() {
        if config.device_id == device_id {
            return Some(config);
        }
    }
    None
}

fn mcp2515_deselect(config: &MCP2515ConfigType) {
    let _ = spi_wait_tx_rx_not_busy(config.spi_channel, 1000);
    dio_writechannel(config.cs_channel, Dio_LevelType::HIGH);
}

pub fn mcp2515_reset(device_id: Mcp2515DeviceId) -> MCP2515ReturnType {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::RESET as u8,
            &mut dummy,
        ); // Send RESET instruction (0xC0) to MCP2515
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}
pub fn mcp2515_set_mode(device_id: Mcp2515DeviceId, mode: MCP2515Mode) -> MCP2515ReturnType {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        //BIT_MODIFY instruction (0x05) to MCP2515
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::BIT_MODIFY as u8,
            &mut dummy,
        );
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Register::CANCTRL as u8,
            &mut dummy,
        ); // Send address of CANCTRL register (0x0F)
        spi_master_transfer_byte(config.spi_channel, CTRL_MODE_MASK, &mut dummy); // Send mask (0xE0)
        spi_master_transfer_byte(config.spi_channel, mode as u8, &mut dummy); // Send desired mode value
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}
// not verified
fn mcp2515_set_baudrate_1mbps(device_id: Mcp2515DeviceId) {
    let _ = mcp2515_write_test(device_id, MCP2515Register::CNF3 as u8, &[0x00, 0x80, 0x00]);
}
fn mcp2515_set_baudrate_500kbps(device_id: Mcp2515DeviceId) {
    let _ = mcp2515_write_test(device_id, MCP2515Register::CNF3 as u8, &[0x01, 0x98, 0x00]);
}
// not verified
fn mcp2515_set_baudrate_250kbps(device_id: Mcp2515DeviceId) {
    let _ = mcp2515_write_test(device_id, MCP2515Register::CNF3 as u8, &[0x02, 0x90, 0x01]);
}
// not verified
fn mcp2515_set_baudrate_125kbps(device_id: Mcp2515DeviceId) {
    let _ = mcp2515_write_test(device_id, MCP2515Register::CNF3 as u8, &[0x02, 0x90, 0x03]);
}
pub fn mcp2515_set_baudrate(device_id: Mcp2515DeviceId, baudrate: MCP2515BaudRate) {
    match baudrate {
        MCP2515BaudRate::BAUD_500KBPS => mcp2515_set_baudrate_500kbps(device_id),
        MCP2515BaudRate::BAUD_250KBPS => mcp2515_set_baudrate_250kbps(device_id),
        MCP2515BaudRate::BAUD_125KBPS => mcp2515_set_baudrate_125kbps(device_id),
        MCP2515BaudRate::BAUD_1MBPS => mcp2515_set_baudrate_1mbps(device_id),
    }
}

pub fn mcp2515_write_test(
    device_id: Mcp2515DeviceId,
    address: u8,
    data: &[u8],
) -> MCP2515ReturnType {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::WRITE as u8,
            &mut dummy,
        ); // Send WRITE instruction (0x02) to MCP2515
        spi_master_transfer_byte(config.spi_channel, address, &mut dummy); // Send address to write to MCP2515
        for &byte in data {
            spi_master_transfer_byte(config.spi_channel, byte, &mut dummy); // Send data bytes
        }
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}

pub fn mcp2515_bit_modify(
    device_id: Mcp2515DeviceId,
    address: u8,
    mask: u8,
    data: u8,
) -> MCP2515ReturnType {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW);
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::BIT_MODIFY as u8,
            &mut dummy,
        );
        spi_master_transfer_byte(config.spi_channel, address, &mut dummy);
        spi_master_transfer_byte(config.spi_channel, mask, &mut dummy);
        spi_master_transfer_byte(config.spi_channel, data, &mut dummy);
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}

pub fn mcp2515_abort_tx_buffer(device_id: Mcp2515DeviceId, txbuffer: u8) -> MCP2515ReturnType {
    let tx_ctrl_address = match txbuffer {
        0 => MCP2515Register::TXB0CTRL as u8,
        1 => MCP2515Register::TXB1CTRL as u8,
        2 => MCP2515Register::TXB2CTRL as u8,
        _ => return MCP2515ReturnType::MCP2515_E_NOT_OK,
    };
    mcp2515_bit_modify(device_id, tx_ctrl_address, 0x78, 0x00)
}

/* API MCP2515 for Can Driver */
fn mcp2515_canid_standard_to_registers(can_id: u32) -> (u8, u8, u8, u8) {
    let sidh = ((can_id >> 3) & 0xFF) as u8;
    let sidl = ((can_id << 5) & 0xE0) as u8; // Only the top 3 bits of SIDL are used for standard IDs
    let eid8 = 0u8; // Not used for standard IDs
    let eid0 = 0u8; // Not used for standard IDs
    (sidh, sidl, eid8, eid0)
}
fn mcp2515_canid_extended_to_registers(can_id: u32) -> (u8, u8, u8, u8) {
    let exide = 0x08; // Extended Identifier Enable bit in SIDL
    let sidh = ((can_id >> 21) & 0xFF) as u8;
    let sidl = exide | (((can_id >> 16) & 0x03) << 5 | ((can_id >> 18) & 0x07)) as u8; // SIDL uses bits 18-20 and bits 16-17
    let eid8 = ((can_id >> 8) & 0xFF) as u8;
    let eid0 = (can_id & 0xFF) as u8;
    (sidh, sidl, eid8, eid0)
}
pub fn mcp2515_write_header(
    device_id: Mcp2515DeviceId,
    can_id: u32,
    dlc: u8,
    txbuffer: u8,
    standard: bool,
) -> MCP2515ReturnType {
    if dlc > 8 {
        return MCP2515ReturnType::MCP2515_E_NOT_OK; // DLC cannot be greater than 8
    }
    let tx_header_address = match txbuffer {
        0 => MCP2515Register::TXB0SIDH as u8,
        1 => MCP2515Register::TXB1SIDH as u8,
        2 => MCP2515Register::TXB2SIDH as u8,
        _ => return MCP2515ReturnType::MCP2515_E_NOT_OK,
    };
    let (sidh, sidl, eid8, eid0) = if standard {
        mcp2515_canid_standard_to_registers(can_id)
    } else {
        mcp2515_canid_extended_to_registers(can_id)
    };
    let config = mcp2515_get_config(device_id);
    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::WRITE as u8,
            &mut dummy,
        ); // Send WRITE instruction (0x02) to MCP2515
        spi_master_transfer_byte(config.spi_channel, tx_header_address, &mut dummy); // Send address of TXBnSIDH register
        spi_master_transfer_byte(config.spi_channel, sidh, &mut dummy); // Send SIDH
        spi_master_transfer_byte(config.spi_channel, sidl, &mut dummy); // Send SIDL
        spi_master_transfer_byte(config.spi_channel, eid8, &mut dummy); // Send EID8
        spi_master_transfer_byte(config.spi_channel, eid0, &mut dummy); // Send EID0
        spi_master_transfer_byte(config.spi_channel, dlc, &mut dummy); // Send DLC
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}
pub fn mcp2515_write_data(
    device_id: Mcp2515DeviceId,
    txbuffer: u8,
    data: *const [u8],
) -> MCP2515ReturnType {
    let data = unsafe { &*data };
    let tx_data_address = match txbuffer {
        0 => MCP2515Register::TXB0D0 as u8,
        1 => MCP2515Register::TXB1D0 as u8,
        2 => MCP2515Register::TXB2D0 as u8,
        _ => return MCP2515ReturnType::MCP2515_E_NOT_OK,
    };
    let config = mcp2515_get_config(device_id);
    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::WRITE as u8,
            &mut dummy,
        ); // Send WRITE instruction (0x02) to MCP2515
        spi_master_transfer_byte(config.spi_channel, tx_data_address, &mut dummy); // Send address of TXBnD0 register
        for &byte in data {
            spi_master_transfer_byte(config.spi_channel, byte, &mut dummy); // Send data bytes
        }
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}

pub fn mcp2515_tx_buffer_is_pending(device_id: Mcp2515DeviceId, txbuffer: u8) -> Option<bool> {
    let tx_ctrl_address = match txbuffer {
        0 => MCP2515Register::TXB0CTRL as u8,
        1 => MCP2515Register::TXB1CTRL as u8,
        2 => MCP2515Register::TXB2CTRL as u8,
        _ => return None,
    };
    let mut tx_ctrl = [0u8; 1];
    if mcp2515_read(device_id, tx_ctrl_address, &mut tx_ctrl) != MCP2515ReturnType::MCP2515_E_OK {
        return None;
    }
    Some((tx_ctrl[0] & 0x08) != 0)
}

pub fn mcp_2515_request_to_send(
    device_id: Mcp2515DeviceId,
    tx_buffer_number: u8,
) -> MCP2515ReturnType {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        let rts_command = match tx_buffer_number {
            0 => MCP2515Instruction::RTS_TXB0 as u8,
            1 => MCP2515Instruction::RTS_TXB1 as u8,
            2 => MCP2515Instruction::RTS_TXB2 as u8,
            _ => return MCP2515ReturnType::MCP2515_E_NOT_OK, // Invalid buffer number
        };
        spi_master_transfer_byte(config.spi_channel, rts_command, &mut dummy); // Send RTS command to MCP2515
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}

pub fn mcp2515_read(
    device_id: Mcp2515DeviceId,
    address: u8,
    buffer: &mut [u8],
) -> MCP2515ReturnType {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        if spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::READ as u8,
            &mut dummy,
        ) != crate::mcal::spi_type::Spi_ReturnType::SPI_E_OK
        {
            mcp2515_deselect(config);
            return MCP2515ReturnType::MCP2515_E_NOT_OK;
        }
        if spi_master_transfer_byte(config.spi_channel, address, &mut dummy)
            != crate::mcal::spi_type::Spi_ReturnType::SPI_E_OK
        {
            mcp2515_deselect(config);
            return MCP2515ReturnType::MCP2515_E_NOT_OK;
        }
        for byte in buffer.iter_mut() {
            if spi_master_transfer_byte(config.spi_channel, 0x00, byte)
                != crate::mcal::spi_type::Spi_ReturnType::SPI_E_OK
            {
                mcp2515_deselect(config);
                return MCP2515ReturnType::MCP2515_E_NOT_OK;
            }
        }
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}

pub fn mcp2515_read_rx_buffer(
    device_id: Mcp2515DeviceId,
    rx_buffer: u8,
    buffer: &mut [u8],
) -> MCP2515ReturnType {
    let instruction = match rx_buffer {
        0 => MCP2515Instruction::READ_RXB0SIDH as u8,
        1 => MCP2515Instruction::READ_RXB1SIDH as u8,
        _ => return MCP2515ReturnType::MCP2515_E_NOT_OK,
    };
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW);
        if spi_master_transfer_byte(config.spi_channel, instruction, &mut dummy)
            != crate::mcal::spi_type::Spi_ReturnType::SPI_E_OK
        {
            mcp2515_deselect(config);
            return MCP2515ReturnType::MCP2515_E_NOT_OK;
        }
        for byte in buffer.iter_mut() {
            if spi_master_transfer_byte(config.spi_channel, 0x00, byte)
                != crate::mcal::spi_type::Spi_ReturnType::SPI_E_OK
            {
                mcp2515_deselect(config);
                return MCP2515ReturnType::MCP2515_E_NOT_OK;
            }
        }
        mcp2515_deselect(config);
        MCP2515ReturnType::MCP2515_E_OK
    } else {
        MCP2515ReturnType::MCP2515_E_NOT_OK
    }
}

pub fn mcp2515_enable_interrupt_transmit(device_id: Mcp2515DeviceId) {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::WRITE as u8,
            &mut dummy,
        ); // Send WRITE instruction (0x02) to MCP2515
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Register::CANINTE as u8,
            &mut dummy,
        ); // Send address of CANINTE register (0x2B)
        spi_master_transfer_byte(config.spi_channel, 0x01, &mut dummy); // Enable transmit interrupt (TX0IE)
        mcp2515_deselect(config);
    }
}
pub fn mcp2515_disable_interrupt_transmit(device_id: Mcp2515DeviceId) {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::WRITE as u8,
            &mut dummy,
        ); // Send WRITE instruction (0x02) to MCP2515
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Register::CANINTE as u8,
            &mut dummy,
        ); // Send address of CANINTE register (0x2B)
        spi_master_transfer_byte(config.spi_channel, 0x00, &mut dummy); // Disable transmit interrupt (TX0IE)
        mcp2515_deselect(config);
    }
}

pub fn mcp2515_enable_interrupt_receive(device_id: Mcp2515DeviceId) {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::WRITE as u8,
            &mut dummy,
        ); // Send WRITE instruction (0x02) to MCP2515
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Register::CANINTE as u8,
            &mut dummy,
        ); // Send address of CANINTE register (0x2B)
        spi_master_transfer_byte(config.spi_channel, 0x03, &mut dummy); // Enable receive interrupt (RX0IE and RX1IE)
        mcp2515_deselect(config);
    }
}
pub fn mcp2515_disable_interrupt_receive(device_id: Mcp2515DeviceId) {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::WRITE as u8,
            &mut dummy,
        ); // Send WRITE instruction (0x02) to MCP2515
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Register::CANINTE as u8,
            &mut dummy,
        ); // Send address of CANINTE register (0x2B)
        spi_master_transfer_byte(config.spi_channel, 0x00, &mut dummy); // Disable receive interrupt (RX0IE and RX1IE)
        mcp2515_deselect(config);
    }
}

pub fn mcp2515_read_status(device_id: Mcp2515DeviceId) -> u8 {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        let mut status = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::READ_STATUS as u8,
            &mut dummy,
        ); // Send READ_STATUS instruction (0xA0) to MCP2515
        spi_master_transfer_byte(config.spi_channel, 0x00, &mut status); // Read status byte
        mcp2515_deselect(config);
        return status; // Return the status byte
    }
    0 // Return 0 if config is not found
}

pub fn mcp2515_read_register_status(device_id: Mcp2515DeviceId) -> u8 {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        let mut status = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::READ as u8,
            &mut dummy,
        ); // Send READ instruction (0x03) to MCP2515
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Register::CANSTAT as u8,
            &mut dummy,
        ); // Send address of CANSTAT register (0x0E)
        spi_master_transfer_byte(config.spi_channel, 0x00, &mut status); // Read status byte
        mcp2515_deselect(config);
        return status; // Return the status byte
    }
    0 // Return 0 if config is not found
}
pub fn mcp2515_read_register_ctrl(device_id: Mcp2515DeviceId) -> u8 {
    let config = mcp2515_get_config(device_id);

    if let Some(config) = config {
        let mut dummy = 0xff;
        let mut ctrl = 0xff;
        dio_writechannel(config.cs_channel, Dio_LevelType::LOW); // Set CS low
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Instruction::READ as u8,
            &mut dummy,
        ); // Send READ instruction (0x03) to MCP2515
        spi_master_transfer_byte(
            config.spi_channel,
            MCP2515Register::CANCTRL as u8,
            &mut dummy,
        ); // Send address of CANCTRL register (0x0F)
        spi_master_transfer_byte(config.spi_channel, 0x00, &mut ctrl); // Read control byte
        mcp2515_deselect(config);
        return ctrl; // Return the control byte
    }
    0 // Return 0 if config is not found
}
