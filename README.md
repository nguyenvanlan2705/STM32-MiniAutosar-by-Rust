# STM32-MiniAutosar-by-Rust

A learning-oriented mini AUTOSAR-style embedded framework written in Rust for STM32F407 and STM32F411.

## Current Status

The active demo currently covers:

- Cargo-feature hardware variants for `stm32f407` and `stm32f411`.
- Custom `no_std` / `no_main` startup with a shared reset path and MCU-specific interrupt vector tables.
- Register-level RCC, GPIO, SYSCFG, EXTI, and NVIC access.
- MCAL-style `Mcu`, `Port`, `Dio`, and `Exti` modules.
- STM32F407 hardware validation completed for the current Port initialization and DIO LED output path on PD12..PD15.
- MCAL-style ADC1 group polling flow with SetupResultBuffer, Start, MainFunction, ReadGroup, Stop, status, and HW-unit ownership.
- MCAL-style `Spi` polling draft with AUTOSAR-like Channel/Job/Sequence sync and async transmit support; current MCP2515 bring-up still uses SPI1 and SPI2 byte helpers as masters.
- MCAL-style `Can` draft over two external MCP2515 controllers.
- STM32F407 native bxCAN1 register layer and hardware-validated silent internal-loopback scenario.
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
- `main.rs` initializes common runtime and dispatches the manual hardware scenario selected in `src/app/test_scenarios/mod.rs`.
- `target/` build output ignored through `.gitignore`.

Run Cargo from the repository directory that contains this `Cargo.toml`:

```powershell
cd C:\Workspace\STM32\Rust\MiniAutosar\STM32-MiniAutosar-by-Rust

# Default variant: STM32F407
cargo build

# STM32F411 variant
cargo build --no-default-features --features stm32f411
```

Running `cargo build` from the parent `D:\STM32\Rust\MiniAutosar` directory fails because that directory does not contain a `Cargo.toml`.

Current build result: both the default STM32F407 variant and the preserved STM32F411 variant build successfully. GPIO and SPI capabilities are selected per MCU so unsupported ports/peripherals are not exposed by the active feature.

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
-> IoHwAb starts logical ADC group 0
-> MCAL ADC MainFunction polls EOC and writes the registered result buffer
-> IoHwAb consumes the completed result through Adc_ReadGroup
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

Current ADC manual scenarios:

```text
AdcSwPollingConvert  validates Setup -> Start -> MainFunction -> ReadGroup
AdcSwPollingStop     validates abort/restart and null-buffer failure paths
```

Current STM32F407 CAN manual scenario:

```text
CanInternalLoopback
    PB8/CAN1_RX AF9 with pull-up, PB9/CAN1_TX AF9
    silent internal loopback; no transceiver required
    sends ID 0x123 and validates TX status plus the complete FIFO0 frame
    expected BXCAN1_LOOPBACK_TEST_RESULT = 1
```

Current SPI async checkpoint:

```text
SPI2 master -> EB channels CMD/ADDR/DATA
Sequence 2 -> Job 1 -> SPI2 EB channels
Spi_ASyncTransmit(SPI_SEQUENCE_2) enqueues the sequence.
Spi_MainFunction_Handling() progresses one async byte step at a time.
Logic analyzer confirms the async SPI2 EB flow works.
With delay(100000), the observed timing is around 1.5 ms per byte in the current test loop.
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
- `docs/Can.md`: native STM32F407 bxCAN checkpoint plus the retained MCP2515 draft.
