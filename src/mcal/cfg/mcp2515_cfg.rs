use crate::mcal::dio_type::Dio_ChannelType;
use crate::mcal::external::mcp2515_type::{
    MCP2515ConfigSetType, MCP2515ConfigType, Mcp2515DeviceId,
};
use crate::register::spi_type::SPINumberType;

pub const MCP2515_CONFIG_SET: MCP2515ConfigSetType = MCP2515ConfigSetType {
    configs: &[
        MCP2515ConfigType {
            device_id: Mcp2515DeviceId::MCP2515_1,
            spi_channel: SPINumberType::SPI1,
            cs_channel: Dio_ChannelType::Mcp2515Cs_1,
            int_channel: Some(Dio_ChannelType::mcp2515Int_1),
            oscillator_hz: 8_000_000, // 8 MHz
        },
        MCP2515ConfigType {
            device_id: Mcp2515DeviceId::MCP2515_2,
            spi_channel: SPINumberType::SPI2,
            cs_channel: Dio_ChannelType::Mcp2515Cs_2,
            int_channel: Some(Dio_ChannelType::mcp2515Int_2),
            oscillator_hz: 8_000_000, // 8 MHz
        },
    ],
};
