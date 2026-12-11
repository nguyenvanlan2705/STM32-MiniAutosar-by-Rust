# Development Log

## Phase 0 - Environment Setup

Done:

- Created Rust embedded project for STM32F411.
- Used target:

```bash
rustup target add thumbv7em-none-eabihf
```

- Configured `.cargo/config.toml`.
- Used `probe-rs`, OpenOCD, Cortex-Debug, SVD, Memory Viewer.
- Debugged:
  - ST-Link WinUSB driver
  - `probe-rs` flashing
  - OpenOCD access error
  - GDB path
  - VS Code memory/peripheral viewer
  - Panic handler missing
  - Interrupt vector missing

## Phase 1 - Basic Rust Embedded

Learned:

- `#![no_std]`
- `#![no_main]`
- `#[entry]`
- `panic-halt`
- `memory.x`
- `link.x`
- `cargo build`
- `cargo run`

Important issue:

```text
#[panic_handler] function required, but not found
```

Fix:

```rust
use panic_halt as _;
```

or define a custom `#[panic_handler]`.

## Phase 2 - HAL GPIO

Initially used `stm32f4xx-hal`.

Learned:

- GPIO split
- GPIO output
- Button input
- `into_push_pull_output`
- `into_pull_down_input`
- `is_high()`
- `set_high()`
- `set_low()`

Then moved away from HAL to build own MCAL from Reference Manual.

## Phase 3 - Register Layer

Started defining registers manually:

- `RCCRegister`
- `PortRegister`
- `SYSCFGRegister`
- `EXTIRegister`
- `NVICRegister`

Important lessons:

- Use `#[repr(C)]` for register structs.
- Use `read_volatile()` and `write_volatile()`.
- Do not read write-only registers like `GPIOx_BSRR`.
- Register layer should not contain high-level logic.

## Phase 4 - Port Driver

Implemented `Port_Init()` style driver.

Responsibilities:

- Enable GPIO clock
- Configure mode
- Configure output type
- Configure speed
- Configure pull-up/pull-down

Important idea:

```text
Port configures pins.
Dio reads/writes pins.
```

## Phase 5 - Dio Driver

Implemented DIO APIs inspired by AUTOSAR:

- `Dio_ReadChannel`
- `Dio_WriteChannel`
- `Dio_FlipChannel`
- `Dio_ReadPort`
- `Dio_WritePort`
- `Dio_ReadOutputChannel`
- `Dio_ReadChannelGroup`
- `Dio_WriteChannelGroup` draft
- Channel config and logical channel mapping
- Channel group config for LED groups on port D

Important design decision:

Application should use logical channels:

```rust
Dio_ChannelType::LedRed
Dio_ChannelType::UserButton
```

not physical pins:

```rust
PORT::D, PIN::P12
```

## Phase 6 - EXTI Driver

Implemented the first EXTI driver path:

- SYSCFG EXTI line mapping
- EXTI IMR enable/disable
- Rising/falling trigger config
- Pending clear
- NVIC enable
- Callback table for EXTI lines
- PA0 -> EXTI0 configuration
- Notification-style APIs:
  - `exti_enable_notification`
  - `exti_disable_notification`
- Config-based callback registration through `callbackfn`
- Pending check helper for grouped interrupt dispatch
- EXTI0 button callback is now routed to IoHwAb button logic
- EXTI callback table now stores callback addresses with `AtomicUsize`

Important rule:

```text
DIO does not know interrupts.
EXTI handles interrupt lines.
Port/SYSCFG configures pin-to-EXTI mapping.
```

## Phase 7 - Startup / Vector Table

Replaced the `cortex-m-rt` startup path with custom startup code:

- Vector table
- Reset handler
- Exception handlers
- Interrupt table
- FPU enable
- `.bss` zero
- `.data` copy
- EXTI0 vector mapping
- EXTI0 vector dispatches into the MCAL EXTI handler
- EXTI1..EXTI4 vector handlers
- EXTI9_5 and EXTI15_10 group handlers
- Group handlers dispatch only pending EXTI lines

Important design rule:

Startup should only dispatch IRQs to MCAL handlers.

Good flow:

```text
Vector Table
    |
    v
EXTI0_IRQHandler
    |
    v
mcal::interrupcallback::exti_irq_handler(LINE0)
    |
    v
Registered callback
```

## Phase 8 - Current LED/Button Demo

Current runnable flow:

```text
Reset
    |
    v
main()
    |
    +-- mcal::mcu::mcu_init()
    +-- mcal::port::port_init()
    +-- mcal::exti::exti_init()
    |
    v
PA0 button rising edge
    |
    v
EXTI0_IRQHandler()
    |
    v
mcal::interrupcallback::exti_irq_handler(LINE0)
    |
    v
registered callback enters IoHwAb button logic
    |
    v
IoHwAb increments BUTTON_COUNT
    |
    v
main loop reads IoHwAb button count and writes LED pattern through IoHwAb LED APIs
```

Hardware mapping currently used by the demo:

- PA0: user button input, pulldown
- PD12: yellow LED
- PD13: orange LED
- PD14: red LED
- PD15: blue LED

Build status:

```text
cargo check --target thumbv7em-none-eabihf
```

passes.

## Phase 9 - IoHwAb Introduction

Started moving demo behavior above MCAL:

- Added `src/bsw/iohwab/button.rs`.
- Added `src/bsw/iohwab/led.rs`.
- Added `src/bsw/iohwab/iohwab_type.rs`.
- Button EXTI callback now increments `BUTTON_COUNT` in IoHwAb.
- Initially, `main.rs` read the button count through `get_button_count()`.
- This direct read has now been superseded by the IoIf RX read path.
- LED operations in `main.rs` now go through IoHwAb APIs:
  - `set_led_state`
  - `led_toggle`
  - `led_set_state_group`
- IoHwAb maps friendly types such as `LedColor`, `LedState`, `Button`, and `LedGroup` to MCAL Dio channels/groups.

## Phase 10 - IoIf RX Indication Draft

Started moving the button event flow above IoHwAb:

- Added `src/bsw/ioif/ioif_type.rs`.
- Added IoIf config. It now lives under `src/bsw/cfg/ioif_cfg.rs`.
- Added `src/bsw/ioif/ioif_rx.rs`.
- Added `src/bsw/ioif/ioif.rs`.
- Added RX PDU config for the user button:
  - PDU ID: `0x100`
  - Peripheral: `DIO`
  - Channel: `BUTTON_USER`
  - Mode: `INTERRUPT`
- Added `IOIF_INDICATION_TABLE` sized from `IOIF_RX_PDU_COUNT`.
- `button_exti_notification()` now calls `ioif_rxindication(0x100)` after updating the button count.
- `ioif_rxindication()` marks the configured RX PDU as active.
- `ioif_init()` clears all RX indications during startup.
- `main.rs` calls `ioif_read_rx_value(0x100, &mut count)` and uses that value for the LED pattern.

Current intended flow:

```text
PA0 rising edge
    |
    v
EXTI0 interrupt
    |
    v
MCAL EXTI dispatcher
    |
    v
IoHwAb button_exti_notification()
    |
    v
IoIf ioif_rxindication(0x100)
    |
    v
IoIf indication table marks RX PDU active
    |
    v
main.rs reads through ioif_read_rx_value()
```

## Phase 11 - IoIf TX Confirmation Draft

Started routing LED output through IoIf TX:

- Added `src/bsw/ioif/ioif_tx.rs`.
- Added TX PDU config for LED outputs:
  - `0x200`: `LED_RED`
  - `0x201`: `LED_ORANGE`
  - `0x202`: `LED_BLUE`
  - `0x203`: `LED_YELLOW`
- Added TX group PDU config for LED groups:
  - `0x300`: `LED_GROUP_RED_BLUE`
  - `0x301`: `LED_GROUP_ORANGE_YELLOW`
- Added `IoIf_TxChannelType` and `IoIf_OutputType`.
- Added `IoIf_TxChannelGroupType` and `IoIf_TxPduGroup`.
- `main.rs` now uses `ioif_write_tx_state()` for normal LED on/off writes.
- `main.rs` now uses `ioif_write_tx_group_state()` for grouped LED writes.
- `IoIf_OutputType::TOGGLE` is supported for single LED TX PDUs.
- `ioif_write_tx_state()` maps TX PDU IDs to IoHwAb LED operations.
- `ioif_write_tx_group_state()` maps TX group PDU IDs to IoHwAb LED group operations.
- `ioif_txconfirmation()` records the write result in `IOIF_TX_CONFIRMATION_TABLE`.
- `ioif_txconfirmation()` is shared by single TX PDU and group TX PDU paths.
- Single TX confirmations are stored in `IOIF_TX_CONFIRMATION_TABLE`.
- Group TX confirmations are stored in `IOIF_TX_GROUP_CONFIRMATION_TABLE`.
- `BUTTON_COUNT`, `IOIF_INDICATION_TABLE`, `IOIF_TX_CONFIRMATION_TABLE`, and `IOIF_TX_GROUP_CONFIRMATION_TABLE` now use `AtomicU8`.
- TX confirmation records command result only. It does not represent the current physical LED ON/OFF state after a toggle.

## Phase 12 - Repository Hygiene

Done:

- Added root `.gitignore`.
- Ignored `target/` build output.
- Removed previously tracked `target/` files from Git index.
- Build artifacts should no longer pollute `git status` after this point.

## Phase 13 - Future BSW/RTE Idea

Planned BSW modules:

- IoHwAb
- IoIf inspired by CanIf
- UsartIf
- PduR
- Com

USART can be used to simulate PDU flow:

```text
SOF | ID | LEN | DATA | CRC
```

Then UsartIf can call:

```text
PduR_RxIndication()
PduR_TxConfirmation()
```

## Phase 14 - ComM Draft

Started BSW management layer with ComM:

- Added `src/bsw/management/comm/comm.rs`.
- Added `src/bsw/management/comm/comm_type.rs`.
- Added generated-style ComM config in `src/bsw/cfg/comm_cfg.rs`.
- Added `ComMUser` as a config-level type:
  - `APP_GPIO`
  - `DIAG_USART`
  - `MANAGEMENT_CAN`
  - `APP_SPI`
- Added network handles:
  - `GPIO`
  - `USART`
  - `CAN`
  - `SPI`
- Added current mode table and requested mode table using `AtomicU8`.
- Added `comm_requestcommode()` to store requested mode by configured user.
- Added `comm_mainfunction()` to process requested mode into current mode.
- Added `comm_getcurrentcommode()` to read the current network mode.

Important ComM lesson:

```text
comm_requestcommode() receives a request.
comm_mainfunction() processes the request.
comm_getcurrentcommode() reports current mode.
```

Current limitation:

```text
SILENT_COMMUNICATION has no real transition trigger yet because BusSM/Nm/timer flow is not implemented.
```

## Phase 15 - Clock and SysTick

Started the first timer/clock direction and enabled the first system tick path:

- Added register clock helper layer:
  - `src/register/type/clock_type.rs`
  - `src/register/src/clock.rs`
- Moved HSI enable flow behind MCAL Mcu init:
  - `mcal::mcu::mcu_init()`
  - `mcal::mcu::mcu_get_system_clock_hz()`
- Added SysTick register block:
  - `src/register/type/systick_type.rs`
- Added low-level SysTick init draft:
  - `src/register/src/systick.rs`
  - `systick_init(core_clock_hz, tick_hz)`
- Added SysTick vector entry in startup.
- `SysTick_Handler` now dispatches into the MCAL Mcu tick handler.
- Added `SYSTEM_TICK_COUNT` as an `AtomicU32` tick counter.
- Added `mcu_get_system_tick_count()` for scheduler/runtime code.
- `main.rs` now initializes SysTick through `mcu_init_systick_1ms()`.

Important clock lesson:

```text
The value 16 MHz is not stored directly in an RCC register.
RCC registers store the selected clock source.
If SYSCLK source is HSI, software knows from the reference manual that HSI is 16 MHz.
```

Important SysTick lesson:

```text
SysTick_Handler must be short.
It should increment or dispatch a tick handler, then return.
Do not place delay loops, logging, or application logic inside SysTick_Handler.
```

## Phase 16 - Cyclic Scheduler Draft

Added the first cooperative/cyclic scheduler service:

- Added `src/bsw/services/scheduler.rs`.
- Added `src/bsw/services/scheduler_type.rs`.
- Added generated-style scheduler config in `src/bsw/cfg/scheduler_cfg.rs`.
- Added runnable config table with 1 ms, 10 ms, 100 ms, and 500 ms periodic runnables.
- `main.rs` now initializes the scheduler and calls one scheduler entry point:

```rust
loop {
    scheduler_mainfunction();
}
```

Current scheduler flow:

```text
SysTick_Handler
    |
    v
mcu::systick_1ms_handler()
    |
    v
SYSTEM_TICK_COUNT += 1
    |
    v
main loop
    |
    v
scheduler_mainfunction()
    |
    v
check each runnable period using mcu_get_system_tick_count()
```

Current runnable mapping:

```text
1 ms    button app + LED pattern when GPIO network is FULL_COMMUNICATION
10 ms   comm_mainfunction()
100 ms  reserved
500 ms  LED toggle demo when GPIO network is FULL_COMMUNICATION
```

Important scheduler lesson:

```text
Scheduler decides when a runnable is called.
ComM decides whether a network is allowed to run application logic.
SysTick only provides time; it does not run application tasks directly.
```

Important runtime-state lesson:

```text
Scheduler config is const.
Scheduler last-run tick state must be static because it changes at runtime.
```

## Phase 17 - ComM Internal State Draft

Added a simple internal state table to the ComM draft:

- Added `COMM_INTERNALSTATE` as an `AtomicU8` table.
- Added `comm_get_internal_state()`.
- Added `comm_set_internal_state()`.
- Added `comm_transition_state()`.
- Added `comm_internal_state_to_current_mode()`.
- `comm_mainfunction()` now transitions internal state first, then updates current communication mode.

Current simple transition idea:

```text
NO_COM_NO_PENDING_REQUEST + FULL request
    -> NO_COM_REQUEST_PENDING

NO_COM_REQUEST_PENDING + FULL request
    -> FULL_COM_NETWORK_REQUESTED

FULL_COM_NETWORK_REQUESTED + NO request
    -> FULL_COM_READY_SLEEP

FULL_COM_READY_SLEEP + NO request
    -> NO_COM_NO_PENDING_REQUEST
```

Important ComM state lesson:

```text
Requested mode is an input.
Internal state is ComM's private state machine.
Current mode is what ComM reports to other modules.
```

## Phase 18 - USART Register/MCAL Draft

Started the first USART direction using USART2:

- Added `src/register/type/usart_type.rs`.
- Added `src/register/src/usart.rs`.
- Added `src/mcal/src/usart.rs`.
- Added `src/mcal/cfg/usart_cfg.rs`.
- Added USART register block:
  - `SR`
  - `DR`
  - `BRR`
  - `CR1`
  - `CR2`
  - `CR3`
  - `GTPR`
- Added USART instances:
  - `USART1`
  - `USART2`
  - `USART6`
- Added low-level helpers:
  - enable USART peripheral clock
  - set baud rate
  - enable TX/RX
  - enable USART
  - polling write
  - polling read
  - RXNE interrupt enable draft
- Added PA2/PA3 alternate-function config for USART2:
  - PA2: USART2_TX, AF7
  - PA3: USART2_RX, AF7
- Port config now carries an `alternate_function` field.
- Port init writes GPIO AFR when a pin is configured as alternate function.
- `scheduler_oneshot_task()` now initializes USART2 at 9600 baud.
- Added MCAL USART polling wrappers:
  - `usart_write_bytes()`
  - `usart_write_string()`
  - `usart_read_bytes()`
  - `usart_read_string()`
- Added a scheduler 1000 ms USART TX demo runnable.
- USART TX through the MCAL polling path has been hardware-tested successfully.
- Added USART2 interrupt dispatch through `USART2_IRQHandler`.
- Added NVIC enable helper usage for USART2 IRQ.
- Added MCAL USART async TX state:
  - static TX buffer
  - TX length
  - TX index
  - TX busy flag
- Added `usart_start_send_async()` to request interrupt-driven TX.
- USART TX through the MCAL interrupt path has been hardware-tested successfully.
- Added the first USART RX scheduler/interrupt draft:
  - `scheduler_runnable_5ms()` checks USART RX only when GPIO network is `FULL_COMMUNICATION`
  - MCAL USART has per-channel RX buffer, RX length, RX index, and RX busy state
  - `USART2_IRQHandler` dispatches RX/TX handling through `usart_irq_handler()`
  - RX testing with scheduler and interrupt is now behaving better than the earlier direct-read approach
- Refined the MCAL USART async concept toward explicit state-machine APIs:
  - `usart_start_send_async()`
  - `usart_get_tx_status()`
  - `usart_start_receive_async()`
  - `usart_get_rx_status()`
  - `usart_read_received_async_data()`
- Cleaned up key USART async state details:
  - TX rejects empty data and data larger than the 128-byte TX buffer before starting
  - TX done state is reset when a new TX request starts
  - RX done state is reset when a new RX request starts
  - RX completion is set immediately after the expected byte count is received

Important USART lesson:

```text
GPIO alternate mode is not enough.
The GPIO AFR register must select the peripheral function, such as AF7 for USART2 PA2/PA3.
```

Current USART limitation:

```text
USART TX interrupt is active through the scheduler 1000 ms runnable.
USART RX is drafted and has started working better through the scheduler/interrupt test path.
TX/RX now use a clearer start/status/read-or-complete concept, similar to a small asynchronous state machine.
Current scheduler USART usage is now a basic UsartIf TX/RX test on top of MCAL USART.
Baud calculation currently assumes the USART peripheral clock equals the simple system clock.
Later USART2 should use PCLK1, while USART1/USART6 should use PCLK2.
```

## Phase 19 - ADC and IoHwAb Sensor Draft

Started the first analog input direction using ADC1:

- Added ADC register layer for ADC1.
- Added MCAL ADC config under `src/mcal/cfg/adc_cfg.rs`.
- Added MCAL ADC type definitions under `src/mcal/type/adc_type.rs`.
- Added MCAL ADC implementation under `src/mcal/src/adc.rs`.
- Corrected ADC1 base address to `0x4001_2000`.
- Configured PB0 as analog input for `ADC_CHANNEL_8`.
- Added ADC channel config:
  - channel: `ADC_CHANNEL_8`
  - mode: single conversion
  - sample time: 84 cycles
  - resolution: 12-bit
  - alignment: right
  - method: polling
- Added IoHwAb Sensor draft:
  - `src/bsw/iohwab/sensor.rs`
  - `src/bsw/cfg/iohwab_sensor_cfg.rs`
  - `SensorType::LM35`
- Added IoIf RX PDU for LM35:
  - PDU ID: `0x101`
  - peripheral: `ADC`
  - channel: `SENSOR_LM35`
  - mode: `POLLING`
- Added temperature application draft:
  - `src/app/temperature_app.rs`
- Scheduler now calls `iohwab_sensor_mainfunction()` from the 10 ms runnable.
- The 1 ms runnable reads the latest sensor value through IoIf and converts raw ADC data to a temperature estimate.

Important ADC lesson:

```text
ADC channel number is not always the same as GPIO pin number.
ADC_CHANNEL_8 maps to PB0 on STM32F411, not PA8.
```

Important scheduler lesson:

```text
Do not block inside scheduler runnables waiting for ADC EOC.
Start conversion and poll completion as separate state-machine steps.
```

Current ADC sensor state flow:

```text
SENSOR_IDLE
    -> start ADC conversion
    -> SENSOR_CONVERTING

SENSOR_CONVERTING
    -> check EOC once
    -> if not complete, return and keep CONVERTING
    -> if complete, read DR and save cached value
    -> SENSOR_COMPLETE

SENSOR_COMPLETE
    -> IoIf/App reads latest cached value
    -> SENSOR_IDLE
```

Hardware validation checkpoint:

```text
PB0 connected to GND   -> raw near 0
PB0 connected to 3.3 V -> raw near 4095
```

This indicates the ADC driver, ADC1 base address, and channel/pin mapping are basically correct.

LM35 validation remains pending until the sensor module and wiring can be checked with a multimeter or a replacement module.

## Phase 20 - SPI Register/MCAL Loopback Draft

Started the first SPI direction using SPI1 and SPI2 on the same STM32F411 Discovery board:

- Added SPI register/type/config/MCAL draft files.
- Configured SPI1 as polling master.
- Configured SPI2 as polling slave.
- Added SPI1 pin config:
  - PA4: software NSS GPIO placeholder
  - PA5: SPI1_SCK AF5
  - PA6: SPI1_MISO AF5
  - PA7: SPI1_MOSI AF5
- Added SPI2 pin config:
  - PA12: software NSS GPIO placeholder
  - PB13: SPI2_SCK AF5
  - PB14: SPI2_MISO AF5
  - PB15: SPI2_MOSI AF5
- Hardware loopback wiring is:
  - PA5 -> PB13
  - PA7 -> PB15
  - PA6 <- PB14
- Added master/slave-oriented MCAL APIs:
  - `spi_master_transfer_byte()`
  - `spi_slave_preload_byte()`
  - `spi_slave_ready_to_receive()`
  - `spi_slave_receive_byte()`
- `spi_slave_ready_to_receive()` now checks RXNE instead of using BSY as a read-ready condition.
- Added `Dio_ChannelType::OnboardSpiSensorCs` mapped to PE3.
- `spi_init()` now forces PE3 HIGH before configuring SPI channels so the onboard SPI sensor does not drive SPI1 MISO.

Important SPI lesson:

SPI MISO stability depends on the whole bus, not only the selected test wires.
On STM32F411 Discovery, the onboard SPI sensor shares SPI1 pins.
After a full power cycle, PE3 must be driven HIGH to keep that sensor deselected before SPI1 loopback testing.

Current SPI status:

```text
SPI1 master polling transfer is hardware-tested.
SPI2 slave polling preload/receive is hardware-tested.
Logic analyzer can observe SPI clock/data after wiring and mode settings are corrected.
Power-cycle MISO instability is resolved by moving PE3 deselect handling into spi_init().
```

## Phase 21 - MCP2515 Bring-Up over SPI

Started MCP2515 external CAN controller bring-up on top of the current MCAL SPI byte-level helper.

Added/drafted:

- `src/mcal/external/mcp2515_type.rs`
- `src/mcal/external/mcp2515.rs`
- `src/mcal/cfg/mcp2515_cfg.rs`
- Initial MCP2515 config mapped one device; current config has since moved to two devices:
  - `MCP2515_1` on `SPI1`
  - `MCP2515_2` on `SPI2`
  - oscillator: 8 MHz
  - CAN baudrate comes from CAN controller config
- Basic MCP2515 commands:
  - reset
  - read register
  - write register
  - bit modify
  - read quick status
  - set mode
  - write CNF1/CNF2/CNF3 for baudrate

Important MCP2515 validation notes:

```text
READ_STATUS instruction 0xA0 returns quick RX/TX buffer flags.
It does not return the CANSTAT register.
```

To check MCP2515 mode:

```text
Read CANCTRL register 0x0F, then mask with 0xE0.
Read CANSTAT register 0x0E, then mask with 0xE0.
```

Current init ends with:

```text
mcp2515_set_mode(..., NORMAL)
```

Therefore reading `CANCTRL = 0x07` after init is acceptable because:

```text
0x07 & 0xE0 = 0x00 -> NORMAL mode bits
```

The current SPI/MCP2515 path is still a bring-up path, not a full AUTOSAR SPI Channel/Job/Sequence implementation.
The byte-level SPI helper is intentionally kept for hardware validation before refactoring SPI toward AUTOSAR concepts.

## Phase 22 - CAN Driver Draft over Two MCP2515 Controllers

Moved from single-MCP register bring-up toward a CAN driver draft with two MCP2515 modules:

- Added AUTOSAR-like CAN types:
  - `Can_ConfigType`
  - `Can_ControllerConfigType`
  - `Can_HardwareObjectConfigType`
  - `Can_PduType`
  - `Can_ReturnType`
  - `Can_StateTransitionType`
  - HTH/HRH/HOH-related config fields
- Added CAN config:
  - controller 0 -> `MCP2515_1`
  - controller 1 -> `MCP2515_2`
  - HTH0/HRH0 on controller 0
  - HTH1/HRH1 on controller 1
- Added CAN driver draft:
  - `can_init()`
  - `can_setcontrollermode()`
  - `can_getcontrollermode()`
  - `can_write()`
- `scheduler_oneshot_task()` now initializes SPI and then calls `can_init(&CAN_CONFIG)`.
- MCP2515_1 is mapped to SPI1.
- MCP2515_2 is mapped to SPI2.
- SPI1 and SPI2 are now configured as masters for two external MCP2515 modules.

Important CAN config lesson:

```text
controller_id is the CAN driver's controller id.
mcp2515_device_id maps that CAN controller to the physical MCP2515 module.
controller_ref in a HOH points to controller_id.
```

Important MCP2515 CNF lesson:

```text
CNF3 = 0x28
CNF2 = 0x29
CNF1 = 0x2A
```

MCP2515 multi-byte writes auto-increment upward.
Therefore 500 kbps timing for an 8 MHz crystal is written starting at `CNF3`:

```text
[CNF3, CNF2, CNF1] = [0x01, 0x98, 0x00]
```

Writing three bytes starting at `CNF1 = 0x2A` is wrong because the following bytes go into:

```text
0x2B CANINTE
0x2C CANINTF
```

Current 500 kbps timing:

```text
CNF1 = 0x00
CNF2 = 0x98
CNF3 = 0x01
sample point around 75%
```

Main bring-up flow was reduced for logic analyzer testing:

```text
MCP2515_2 sends ID 0x123 with payload 00 01 02 03 04 05 06 07
request_pending prevents sending another request immediately
MCP2515_1 polls CANINTF only while waiting
if RX0IF/RX1IF is set:
    read RXB0D0/RXB1D0
    compare payload
    clear matching RX flag
    respond with ID 0x321 payload 55
timeout:
    abort MCP2515_2 TXB0
    clear MCP2515_1 RX flags
```

Important bring-up lesson:

```text
Do not spam diagnostic SPI reads while waiting for RX.
Every diagnostic read is another SPI transaction and can change the timing seen on the logic analyzer.
```

Blocking SPI decision:

```text
MCP2515 helpers still use spi_master_transfer_byte().
Switching to non-blocking SPI should happen later at transaction level, not byte-by-byte in the current bring-up loop.
CS must stay LOW across the whole MCP2515 command.
```

Current MCP2515 pause decision:

```text
SPI access to MCP2515_1 and MCP2515_2 is working.
MCP2515 READ_STATUS and CANSTAT/CANCTRL reads respond correctly.
MCP2515_1 can load TX header/data and accept RTS.
After RTS, MCP2515_1 reports TXB0CTRL = 0x18 and TEC = 24.
TXB0CTRL = 0x18 means TXREQ + TXERR.
MCP2515_2 remains in NORMAL mode with correct 500 kbps timing and accept-all RX buffers, but CANINTF stays 0 and REC stays 0.
```

Conclusion:

```text
The software path reaches MCP2515_1 TX.
The remaining failure is treated as CAN physical/ACK bring-up, likely outside the CAN driver logic.
CAN over MCP2515 is parked until a more reliable CAN setup or STM32F407/native-CAN board is available.
The project returns to SPI and ADC AUTOSAR-style MCAL API work.
```

## Phase 23 - SPI AUTOSAR API Refactor Direction

Decision:

```text
Keep the existing hardware-tested SPI byte-level helper functions.
Do not expose them as the final AUTOSAR-like public SPI API.
Use them as internal/building-block functions while designing the proper SPI driver API.
```

Target concepts:

```text
Spi Channel  -> configured data unit and buffer handling
Spi Job      -> one chip-select controlled transfer using one or more channels
Spi Sequence -> ordered group of jobs submitted to the SPI driver
```

Target public API direction:

```text
Spi_Init(config)
Spi_SetupEB(channel, src, dest, length)
Spi_SyncTransmit(sequence)
Spi_AsyncTransmit(sequence)
Spi_MainFunction_Handling()
Spi_GetStatus()
Spi_GetJobResult(job)
Spi_GetSequenceResult(sequence)
```

Implementation rule:

```text
Start with Spi_SyncTransmit() backed by the known-good polling byte transfer.
Only add async/non-blocking behavior after the sync Channel/Job/Sequence model is clear.
Keep MCP2515 direct byte access as a bring-up helper until the SPI abstraction is stable.
```

## Phase 24 - SPI AUTOSAR SyncTransmit Draft

Updated the MCAL SPI source layout and public API direction:

```text
src/mcal/spi/spi.rs                 public AUTOSAR-like SPI API draft
src/mcal/spi/spi_type.rs            public SPI types
src/mcal/spi/spi_internal.rs        internal polling byte/state helpers
src/mcal/spi/spi_internal_type.rs   internal helper types
src/mcal/cfg/spi_cfg.rs             generated-style SPI config and runtime state
```

Implemented the first synchronous AUTOSAR-like SPI flow:

```text
Spi_Init(config)
    +-- deselect onboard SPI sensor and MCP2515 CS lines
    +-- configure SPI1/SPI2 hardware units
    +-- initialize runtime result/status state

Spi_WriteIB(channel, data)
    +-- copy app TX data into MCAL internal buffer

Spi_ReadIB(channel, data)
    +-- copy MCAL internal RX buffer back to app

Spi_SetupEB(channel, src, dest, length)
    +-- store external app buffer pointers for a configured EB channel

Spi_SyncTransmit(sequence)
    +-- execute configured jobs in order
    +-- assert/deassert job CS when configured
    +-- transfer each channel through the internal polling byte helper
    +-- update channel/job/sequence/global results
```

Current SPI config checkpoint:

```text
SPI1 is master and uses IB channels for MCP2515_1-style command/address/data slots.
SPI2 is master and uses EB channels for MCP2515_2-style command/address/data slots.
Job CS ownership is configured at job level.
Sequence 0 runs job 0 then job 1.
```

Important sync-transmit error rule:

```text
If an error happens before the driver enters BUSY, return SPI_E_NOT_OK without changing runtime state.
If an error happens after BUSY, mark the active runtime result failed and return global status to IDLE.
If an error happens after CS is active, deassert CS before returning SPI_E_NOT_OK.
```

## Phase 25 - SPI AsyncTransmit/MainFunction Base

Implemented the first non-blocking AUTOSAR-like SPI async path:

```text
Spi_ASyncTransmit(sequence)
    +-- validate sequence
    +-- enqueue sequence
    +-- set sequence PENDING
    +-- set referenced jobs QUEUED
    +-- return immediately

Spi_MainFunction_Handling()
    +-- activate queued sequence
    +-- start one job and assert CS
    +-- start or poll one byte per call
    +-- save RX into EB/IB storage
    +-- advance byte, channel, job, and sequence indexes
    +-- deassert CS when a job completes
    +-- mark channel/job/sequence OK or FAILED
    +-- remove completed sequence from queue
```

The long sync/async functions were split into smaller helpers:

```text
Sync helpers:
    Spi_SyncTransmitEBChannel
    Spi_SyncTransmitIBChannel
    Spi_SyncTransmitChannel

Async helpers:
    Spi_StartNextAsyncSequence
    Spi_StartAsyncJobIfQueued
    Spi_StartAsyncByte
    Spi_PollAsyncByte
    Spi_FinishAsyncChannelIfDone
    Spi_FinishAsyncJob
    Spi_FinishAsyncSequence
```

Hardware checkpoint:

```text
main.rs currently tests SPI2 EB async transmit through SPI_SEQUENCE_2.
Spi_ASyncTransmit(SPI_SEQUENCE_2) works.
Spi_MainFunction_Handling() progresses the transfer without blocking in a wait loop.
Logic analyzer confirms the async SPI2 EB transfer flow.
With delay(100000), the current observed timing is around 1.5 ms per byte.
```

Deferred SPI work:

```text
Interruptible sequence support is not implemented yet.
Priority/preemption should only be evaluated between completed jobs after CS is deasserted.
No preemption should happen in the middle of a channel, byte, or active job transaction.
```

## Phase 26 - SPI Interruptible Sequence and SPI3 Test Path

Added the first interruptible sequence checkpoint for the AUTOSAR-like SPI driver.

Implemented/refined:

- Queue selection now uses the priority of the next Job in each queued Sequence.
- Sequence priority is not modeled as its own config field.
- `max_sequence_priority` was removed from `Spi_GeneralConfigType`.
- `Spi_GetNextJobPriority()` reads priority from the Job at the sequence runtime `job_index`.
- Async scheduler preemption is checked only after `Spi_FinishAsyncJob()`.
- Active job CS is deasserted before any sequence switch can happen.
- Suspended sequence runtime keeps its `job_index/channel_index/byte_index` so it can resume.
- Added SPI3 as a third master HW unit for scheduler priority/preempt testing:
  - `PA15` software CS
  - `PB3` SPI3_SCK AF6
  - `PB4` SPI3_MISO AF6
  - `PB5` SPI3_MOSI AF6
- Added `Dio_ChannelType::Spi3Cs`.
- Added SPI3 IB channels, `SPI_JOB_2`, and `SPI_SEQUENCE_3`.
- Added a gated Job0 preempt-test notification that queues `SPI_SEQUENCE_3` only when the manual preempt scenario enables it.

Current SPI preempt test:

```text
main starts SPI_SEQUENCE_0

SPI_SEQUENCE_0:
    Job0 priority 1 on SPI1
    Job1 priority 2 on SPI2

Test-gated Job0 notification:
    Spi_ASyncTransmit(SPI_SEQUENCE_3)

SPI_SEQUENCE_3:
    Job2 priority 3 on SPI3

Expected order:
    SPI_SEQUENCE_0.Job0
    SPI_SEQUENCE_3.Job2
    SPI_SEQUENCE_0.Job1
```

Current debugger/watch variables:

```text
sequence0_done_count
sequence3_done_count
preempt_observed_count
async_done_count
async_failed_count
```

Important lesson:

```text
AUTOSAR SPI priority belongs to Job, not Sequence.
The scheduler can queue sequences, but priority decisions are made from the next job of each sequence.
```

Hardware note:

```text
SPI3 pins PA15/PB3/PB4/PB5 are configured for the test path.
On STM32F411, these pins may conflict with debug/JTAG/SWO behavior depending on the active debug setup.
```

## Current Status

Completed/mostly completed:

- Register layer for RCC/GPIO/SYSCFG/EXTI/NVIC
- Port MCAL
- Dio MCAL
- Basic MCU clock helper
- EXTI register functions
- EXTI callback table path
- EXTI notification APIs
- EXTI grouped interrupt dispatch
- Custom startup/vector table
- IoHwAb button/LED adapter draft
- IoIf RX indication draft for the PA0 button event
- IoIf TX confirmation draft for LED outputs
- IoIf TX group PDU draft for grouped LED outputs
- LED/button interrupt demo now uses IoIf RX/TX APIs in `main.rs`
- `Dio_WriteChannelGroup` now applies mask/offset logic and preserves bits outside the channel group
- `dio_write_port()` now writes full port values through `ODR`, matching channel-group write semantics
- `main.rs` no longer reads `get_button_count()` directly
- `ioif_read_rx_value()` now returns `IoIf_ReturnType`
- `ioif_read_rx_value()` handles RX mode selection between `INTERRUPT` and `POLLING`
- `ioif_rxindication()` rejects non-`INTERRUPT` RX PDUs
- `ioif_rxindication()` validates the RX PDU index before setting the indication table
- `ioif_txconfirmation()` validates the TX PDU index before setting the confirmation table
- `ioif_txconfirmation()` now handles both single TX PDUs and group TX PDUs
- LED group demo cases now route through `ioif_write_tx_group_state()`
- Single LED TX now supports `IoIf_OutputType::TOGGLE`
- IoHwAb button count and IoIf RX/TX state tables now use `AtomicU8`
- ComM draft exists under `src/bsw/management/comm`
- ComM internal state table draft exists
- ComM is now used by the scheduler to gate GPIO app runnables behind `FULL_COMMUNICATION`
- Register clock and SysTick files exist and SysTick is active as the 1 ms scheduler time base
- Cyclic scheduler draft exists under `src/bsw/services`
- Scheduler config table exists under `src/bsw/cfg/scheduler_cfg.rs`
- Scheduler runtime tick state is sized from the scheduler config table length
- USART register and MCAL init draft exists for USART2 polling
- USART MCAL TX polling path is working
- USART MCAL TX interrupt path is working
- USART MCAL RX scheduler/interrupt draft is connected and working in hardware testing with the current ring-buffer test flow
- USART MCAL async APIs now expose explicit TX/RX status concepts
- USART TX/RX async state cleanup is mostly complete for the current basic test level
- UsartIf TX draft exists on top of MCAL USART:
  - `usartif_transmit()` accepts `PduIdType` and `PduInfoType`
  - UsartIf TX config maps TxPduId 0 to `USART2`
  - scheduler 1000 ms runnable now transmits through UsartIf instead of directly calling MCAL TX
  - UsartIf TX confirmation table exists
- MCAL USART TC interrupt now calls UsartIf TX confirmation by channel.
- UsartIf RX draft exists on top of MCAL USART:
  - scheduler 5 ms runnable uses a static RX test buffer
  - UsartIf `StartOfReception` saves the upper RX buffer pointer/length and resets the RX write index
  - MCAL USART RX interrupt reads `DR` on `RXNE` and pushes bytes into a per-channel RX ring buffer
  - scheduler 5 ms runnable calls UsartIf RX processing so it can pop ring-buffer bytes into the saved upper buffer
  - UsartIf validates a simple delimiter-based frame on CR/LF
  - When CRC is enabled, the current test frame format is `payload + two ASCII hex CRC8 characters + CR/LF`, for example `111F1\n`
  - UsartIf removes the CRC characters from the upper buffer after successful validation and marks RX completed
  - UsartIf marks RX error for too-short frames, CRC mismatch, timeout, or buffer full before delimiter
- MCAL USART detects `FE` and `ORE`, clears hardware error flags, and exposes an error state.
- USART RX moved from the earlier fixed-length interrupt-complete model toward a ring-buffer stream model, reducing overrun risk during terminal testing.
- ADC register and MCAL draft exists for ADC1.
- ADC1 channel 8 is configured through MCAL config and PB0 is configured as analog input through Port config.
- ADC basic hardware sanity checks passed:
  - PB0 tied to GND gives raw value near 0
  - PB0 tied to 3.3 V gives raw value near full scale
- IoHwAb Sensor draft exists for LM35 over ADC channel 8.
- IoHwAb Sensor uses a non-blocking state machine:
  - `SENSOR_IDLE`
  - `SENSOR_CONVERTING`
  - `SENSOR_COMPLETE`
  - `SENSOR_ERROR`
- IoIf RX PDU `0x101` routes ADC sensor latest-value reads to IoHwAb Sensor.
- Temperature app draft reads ADC raw data through IoIf and converts it using `raw * 3.3 / 4095.0 * 100.0`.
- SPI register/MCAL polling draft exists and currently configures SPI1 and SPI2 as masters for two MCP2515 modules.
- SPI public API now has AUTOSAR-like `Spi_Init`, `Spi_SetupEB`, `Spi_WriteIB`, `Spi_ReadIB`, `Spi_SyncTransmit`, `Spi_ASyncTransmit`, and `Spi_MainFunction_Handling` draft support.
- SPI2 EB async transmit through `SPI_SEQUENCE_2` has been hardware-tested successfully.
- SPI source layout is grouped under `src/mcal/spi`, with byte-level helper functions kept in `spi_internal.rs`.
- The older SPI1 master / SPI2 slave loopback path was hardware-tested, and PE3 is still forced high from `spi_init()` to keep the onboard SPI sensor deselected.
- MCP2515 external CAN controller bring-up exists under MCAL external and currently uses SPI byte-level polling helpers.
- Two MCP2515 modules are configured:
  - `MCP2515_1` on SPI1
  - `MCP2515_2` on SPI2
- MCP2515 can be reset, configured for 500 kbps with an 8 MHz oscillator, switched to NORMAL mode, and read through SPI register commands.
- MCAL CAN driver draft can load a CAN PDU through a configured HTH by writing MCP2515 TX header/data and issuing RTS.
- MCP2515 CAN frame exchange is paused because MCP2515_1 reports TXERR/TXREQ and TEC increase after RTS, while MCP2515_2 does not see RX flags.
- `main.rs` is now a small entry point that initializes common runtime and dispatches the selected manual hardware test scenario.
- Port config supports alternate-function selection for PA2/PA3 USART2 AF7
- `main.rs` now runs the app through `scheduler_mainfunction()` instead of directly executing the LED/button demo
- `main.rs` now initializes Mcu through `mcu_init()` instead of calling HSI enable directly
- BSW config files now live under `src/bsw/cfg`
- Register layer files are now grouped under `src/register/type`, `src/register/src`, and `src/register/cfg` while keeping the old public module paths through `src/register/mod.rs`.
- MCAL Port/Dio/Exti configuration objects now live under `src/mcal/cfg`.
- MCAL type files now live under `src/mcal/type` and MCAL driver implementation files now live under `src/mcal/src` while keeping old public module paths through `src/mcal/mod.rs`.
- EXTI callback table no longer uses `static mut`; it uses `AtomicUsize` and a getter API.
- Added global/static datatype notes in `docs/GlobalData.md`.
- Root `.gitignore` and `target/` untracking

Current runtime checkpoint:

```text
Normal scheduler/application direction:
Reset -> main init -> scheduler_init -> scheduler_oneshot_task -> scheduler_mainfunction loop
PA0 EXTI interrupt -> IoHwAb button -> IoIf RX PDU 0x100 -> scheduler 1 ms runnable -> app LED pattern
Scheduler 10 ms runnable -> comm_mainfunction()
Scheduler 10 ms runnable -> IoHwAb Sensor mainfunction for ADC/LM35 draft
Scheduler 500 ms runnable -> LED toggle demo
Scheduler 1000 ms runnable -> UsartIf TX PDU 0 -> USART2 TX interrupt demo
Scheduler 5 ms runnable -> UsartIf RX StartOfReception + RX processing over MCAL USART RX ring buffer + CRC frame validation
Temperature app -> IoIf RX PDU 0x101 -> IoHwAb Sensor latest cached ADC value
SPI manual test scenario -> selected in src/app/test_scenarios/mod.rs -> Spi_MainFunction_Handling progresses the chosen SPI checkpoint
MCP2515 bring-up is parked while SPI async/interruptible concepts are refined
Normal LED writes -> IoIf TX PDU 0x200..0x203
Grouped LED writes -> IoIf TX group PDU 0x300..0x301
```

Current checked-in manual SPI test scenario flow:

```text
main -> scheduler_oneshot_task()
main -> request APP_GPIO FULL_COMMUNICATION
main -> app::test_scenarios::run_active_test()

Select the active scenario in:
    src/app/test_scenarios/mod.rs

Available scenarios:
    spi_async_eb
    spi_priority_queue
    spi_interruptible_preempt
    spi_cancel
```

Current SPI API checkpoint:

```text
Spi_Init
Spi_SetupEB
Spi_WriteIB / Spi_ReadIB
Spi_SyncTransmit
Spi_ASyncTransmit
Spi_MainFunction_Handling
Spi_SetAsyncMode
Spi_Cancel

Manual tests cover:
    SPI2 EB async transmit
    queued sequence priority order
    interruptible preempt at job boundary
    cancel queued sequence before activation
```

Scaffolded or drafted but not yet active in the main flow:

- `src/app`
- `src/rte`
- UsartIf queue/buffer refinement and future PduR connection
- MCAL placeholders for CAN/GPT/PWM/WDG
- SPI is now active as a direct MCAL polling MCP2515 transport, and AUTOSAR-like Channel/Job/Sequence sync and async transmit drafts exist.
- CAN frame transmit exists as a draft `can_write()` path over MCP2515. CAN receive is still handled directly in the test `main.rs` and has not yet been moved into `Can_MainFunction_Read`.
- LM35 hardware validation is pending stable sensor hardware or multimeter confirmation

Next recommended work:

1. Keep direct TX writes as test-only while async TX owns production USART transmission.
2. Add MCU PCLK1/PCLK2 helpers before supporting USART1/USART6 baud rate robustly.
3. Decide whether 1 ms LED pattern logic and 500 ms LED toggle should control the same LEDs or be separated.
4. Refine UsartIf RX naming so StartOfReception, RX processing, and future RxIndication responsibilities are clearer.
5. Refine USART RX framing beyond the current delimiter + CRC8 text test, for example SOF, length field, escape handling, or future PduR routing.
6. Rename old blocking ADC helpers to make them clearly test-only, or remove them after the non-blocking ADC sensor path is stable.
7. Add an ADC ownership rule before configuring multiple ADC sensors.
8. Use the current SPI checkpoint as stable enough to return to ADC API cleanup.
9. Keep current SPI byte helpers as internal bring-up helpers until MCP2515 is safely migrated.
10. Continue ADC AUTOSAR-style API cleanup after SPI public API shape is stable.
11. Keep MCP2515/CAN physical debugging parked until STM32F407/native CAN hardware or a more reliable CAN physical setup is available.
12. Later move MCP2515 RX handling from test `main.rs` into `Can_MainFunction_Read`.
13. Later move TX pending/confirmation behavior into `Can_MainFunction_Write`.

## Phase 24 - ADC Group Read/Stop and Buffer Contract

The ADC1 polling draft now follows a logical group lifecycle rather than exposing channel-level conversion helpers to IoHwAb.

Completed in this checkpoint:

- Added public `Adc_SetupResultBuffer`, `Adc_StartGroupConversion`, `Adc_GetGroupStatus`, `Adc_MainFunction_Handling`, `Adc_ReadGroup`, and `Adc_StopGroupConversion` flow.
- Logical Group IDs are resolved to runtime indices instead of assuming Group ID equals array index.
- Groups sharing an ADC HW unit use an active-group owner.
- Group configuration is loaded when the group becomes active; one `SWSTART` starts the configured regular sequence.
- Polling completion reads ADC1 DR, writes the registered result buffer, releases HW ownership, and changes `ADC_BUSY` to `ADC_COMPLETED`.
- `Adc_ReadGroup` copies the completed result to the caller and returns the one-shot group to `ADC_IDLE`.
- `Adc_StopGroupConversion` accepts an active software-triggered group, aborts ADC1, clears a pending result, releases ownership, and returns the group to `ADC_IDLE`.
- Stop preserves the registered result buffer so the group can restart without a second setup call.
- IoHwAb Sensor now references a logical ADC group and consumes completed data through `Adc_ReadGroup`.
- Added `AdcSwPollingConvert` manual hardware scenario.
- Added `AdcSwPollingStop` scenario covering Stop/restart, stale EOC, null setup buffer, start without buffer, and null read buffer.

Current intentional restriction:

```text
one ADC1 HW unit
one channel per group
single access mode
software-triggered polling completion
```

Next ADC direction:

```text
hardware-validate Stop/buffer negative test
-> DET-style service/error reporting
-> separate generated config from mutable runtime state
-> Adc_DeInit/reset contract
-> multi-group arbitration test
-> notification/interrupt completion
-> DMA-backed multi-channel/streaming support
```

## Phase 26 - STM32F407 Hardware Variant and Port/DIO Bring-up

The project now keeps STM32F411 as a separate Cargo-feature variant while using STM32F407 as the default hardware target.

Completed in this checkpoint:

- Added `stm32f407` and `stm32f411` Cargo features backed by the matching `stm32f4` PAC feature.
- `build.rs` selects `memory_stm32f407.x` or `memory_stm32f411.x` and emits the selected file as `memory.x` for the shared linker script.
- Split startup into shared reset, core exceptions, peripheral handlers, and MCU-specific vector-table modules.
- Added the STM32F407 IRQ table, including the native CAN1 and CAN2 vector positions.
- Preserved a separate STM32F411 IRQ table.
- Corrected the STM32F407 memory layout to use 128 KB contiguous SRAM plus a separate 64 KB CCMRAM region.
- Updated the probe-rs target to `STM32F407VG` for the active board.
- Built and linked both MCU variants successfully at the initial startup/vector split checkpoint.
- Hardware-validated the current MCAL Port initialization and DIO LED output path on STM32F407 using PD12..PD15.

Current follow-up finding after extending the GPIO port enum:

- Resolved the non-exhaustive STM32F411 GPIO match by making the port capability MCU-specific.
- Kept explicit GPIO discriminants so `port as u32` continues to select the correct RCC AHB1 enable bit after feature gating.
- STM32F407 exposes GPIO A..I; STM32F411 exposes GPIO A..E and H for these variants. GPIO J/K were removed because neither selected MCU provides them.
- Reviewed ADC/SPI/USART base addresses against both PAC variants.
- ADC1, SPI1/2/3, and USART1/2/6 use identical base addresses and remain shared.
- SPI4 is now exposed only for STM32F411; using the F407 feature cannot select an unsupported SPI4 instance.
- F407-only ADC2/3 and USART3/UART4/UART5 are documented but intentionally not exposed until their MCAL runtime state, configuration, clock, IRQ, and buffer paths exist.
- Both STM32F407 and STM32F411 builds are clean again.

Build commands from the repository root:

```powershell
# STM32F407 default variant
cargo build

# STM32F411 variant
cargo build --no-default-features --features stm32f411
```

The repository root is `C:\Workspace\STM32\Rust\MiniAutosar\STM32-MiniAutosar-by-Rust`, not its parent directory. Cargo searches the current directory and its parents for `Cargo.toml`.

Next hardware direction:

```text
stable Port/DIO on STM32F407
-> define native bxCAN register layer and configuration
-> CAN polling initialization and loopback
-> external transceiver/bus validation
-> CAN interrupt handlers after polling is stable
```

## Phase 27 - STM32F407 Native bxCAN Silent Loopback

Native CAN1 has completed its first hardware-validated polling checkpoint.

Completed in this checkpoint:

- Added the STM32F407 CAN1/CAN2 controller map and shared 28-bank filter map.
- Added compile-time checks for control, TX mailbox, RX mailbox, filter, and full CAN1 offsets.
- Added APB1 CAN clock enable and peripheral reset handling.
- Added bounded Initialization entry/exit acknowledgement polling.
- Configured 500 kbit/s from the current 16 MHz PCLK1 using BRP 2, TS1 13, TS2 2, and SJW 1.
- Configured silent internal loopback and filter bank 0 as 32-bit accept-all routed to FIFO0.
- Fixed TX header construction so standard/extended ID and RTR bits are written atomically.
- Fixed TXRQ handling so releasing a mailbox preserves its previously loaded header.
- Added RQCP/TXOK/ALST/TERR decoding and RX FIFO frame extraction/release.
- Hardware-validated standard ID `0x123`, DLC 8, payload `01 02 03 04 05 06 07 08`.
- Moved all loopback orchestration and debugger result state out of MCAL into `app/test_scenarios/can_internal_loopback.rs`.
- Restored `main.rs` to common initialization plus selected-scenario dispatch.
- Kept native bxCAN code gated to the STM32F407 feature; the STM32F411 build remains valid.

Root-cause lesson from hardware bring-up:

```text
PB8/CAN1_RX had no transceiver and no pull-up
-> the floating input was observed as dominant
-> bxCAN mode synchronization did not complete
-> enabling the PB8 internal pull-up established a recessive idle level
-> initialization and silent internal loopback passed
```

Next CAN direction:

```text
generated-style native CAN controller/HOH configuration
-> native Can_Init and Can_SetControllerMode integration
-> native Can_Write plus polling TxConfirmation
-> polling FIFO RxIndication
-> external transceiver and second-node normal-mode validation
-> bus-off/error recovery
-> interrupt mode after polling behavior is stable
```
