# STM32-MiniAutosar-by-Rust

A learning-oriented mini AUTOSAR-style embedded framework written in Rust for STM32F411.

## Current Status

The active demo currently covers:

- Custom `no_std` / `no_main` startup and vector table.
- Register-level RCC, GPIO, SYSCFG, EXTI, and NVIC access.
- MCAL-style `Mcu`, `Port`, `Dio`, and `Exti` modules.
- MCAL-style `Adc` basic polling/non-blocking split for ADC1.
- MCAL-style `Spi` polling draft with AUTOSAR-like Channel/Job/Sequence sync transmit support; current MCP2515 bring-up still uses SPI1 and SPI2 byte helpers as masters.
- MCAL-style `Can` draft over two external MCP2515 controllers.
- Register-level clock and SysTick draft.
- Register files are grouped into `src/register/type`, `src/register/src`, and `src/register/cfg`.
- MCAL driver files are grouped by module under `src/mcal/<module>`, while generated-style config remains under `src/mcal/cfg`.
- PA0 user button mapped to EXTI0.
- EXTI0 interrupt dispatched through the custom vector table into the MCAL callback path.
- EXTI1..4 and grouped EXTI9_5 / EXTI15_10 interrupt dispatch scaffolding.
- IoHwAb button notification state.
- IoHwAb LED APIs for PD12..PD15.
- IoIf RX indication draft for the PA0 button event.
- IoIf TX write/toggle/confirmation draft for LED output PD12..PD15.
- IoIf TX group PDU draft for grouped LED writes.
- ComM draft for requested/current communication mode management.
- IoHwAb Sensor draft for LM35 over ADC1 channel 8.
- IoIf RX PDU draft for ADC sensor latest-value reads.
- Two MCP2515 modules are being tested as an external CAN bus over SPI1/SPI2.
- Interrupt/shared state currently uses atomics where practical:
  - `AtomicU8` for small status/count tables.
  - `AtomicUsize` for stored callback addresses in the EXTI callback table.
- `scheduler_oneshot_task()` initializes the platform services and MCAL drivers.
- `main.rs` is currently a dedicated MCP2515/CAN bring-up loop for logic analyzer testing.
- `target/` build output ignored through `.gitignore`.

The current check command passes:

```text
cargo check --target thumbv7em-none-eabihf
```

Warnings are currently expected for AUTOSAR-style names and future APIs that are scaffolded but not used yet.

Current GPIO event flow:

```text
PA0 EXTI0 interrupt
-> MCAL EXTI dispatcher
-> IoHwAb button_exti_notification()
-> IoIf ioif_rxindication(0x100)
-> IoIf indication table marks the RX PDU active
-> main.rs reads the value through ioif_read_rx_value()
-> main.rs writes LED output through ioif_write_tx_state()
-> main.rs toggles LED output through IoIf_OutputType::TOGGLE
-> main.rs writes grouped LED output through ioif_write_tx_group_state()
-> IoIf TxConfirmation records the result
```

Current ComM flow:

```text
main.rs requests APP_GPIO FULL_COMMUNICATION once
-> comm_mainfunction() processes the request in the loop
-> LED/button demo runs when GPIO current mode is FULL_COMMUNICATION
```

Current ADC sensor flow:

```text
PB0 / ADC1_IN8
-> MCAL ADC starts conversion
-> IoHwAb Sensor state machine polls EOC without blocking
-> IoHwAb caches the latest raw value
-> IoIf ioif_read_rx_value(0x101, &mut raw)
-> temperature app converts raw ADC to LM35 temperature estimate
```

Current ADC hardware validation:

```text
PB0 -> GND   raw near 0
PB0 -> 3.3V  raw near 4095
LM35 module validation pending until stable hardware/multimeter check
```

Current MCP2515/CAN checkpoint:

```text
MCP2515_1 -> SPI1 master, CS PA4, INT PA8
MCP2515_2 -> SPI2 master, CS PB12, INT PA9
Both MCP2515 modules use 8 MHz crystals and 500 kbps CAN timing.
MCP2515_2 sends ID 0x123 with payload 00 01 02 03 04 05 06 07.
MCP2515_1 polls CANINTF, reads RXB0/RXB1 data, and responds with ID 0x321 payload 55 when the request payload matches.
The main loop keeps SPI traffic low for logic analyzer inspection.
```

## Documentation

- `docs/Architecture.md`: current architecture and active runtime flow.
- `docs/DevelopmentLog.md`: phase-by-phase progress and next recommended work.
- `docs/Startup.md`: custom startup/vector table notes.
- `docs/Port.md`: Port MCAL status.
- `docs/Dio.md`: Dio MCAL status.
- `docs/Exti.md`: EXTI MCAL status and current PA0 -> EXTI0 flow.
- `docs/ActivationSteps.md`: GPIO, DIO, EXTI, NVIC, RTT, and delay checklist.
- `docs/GlobalData.md`: notes for choosing data types for global/static variables.
- `docs/ComM.md`: current ComM draft, requested/current mode flow, and limitations.
- `docs/SysTick.md`: current SysTick register draft and next tick-counter step.
- `docs/Scheduler.md`: cyclic scheduler notes and runnable mapping.
- `docs/Usart.md`: USART register/MCAL notes.
- `docs/UsartIf.md`: UsartIf TX/RX draft notes.
- `docs/Adc.md`: ADC bring-up, IoHwAb Sensor flow, and LM35 validation notes.
- `docs/Spi.md`: SPI register/MCAL draft, MCP2515 wiring, and STM32F411 Discovery PE3 sensor-CS note.
- `docs/Can.md`: current CAN/MCP2515 driver draft, wiring, bit timing, and logic analyzer test flow.
