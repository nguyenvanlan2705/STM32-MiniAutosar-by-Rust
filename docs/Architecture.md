# MiniRustAutosar Architecture

## Goal

MiniRustAutosar is a learning-oriented Rust embedded framework inspired by AUTOSAR Classic.

Main goals:

- Layered architecture
- Configuration-driven drivers
- MCAL-style APIs
- Register-level hardware access
- Notification/callback flow
- Future BSW/RTE/Application separation

## Current Architecture

```text
Application                  active for button/LED/temperature demo runnables
    |
    v
RTE                          scaffolded; not active in main.rs yet
    |
    v
BSW                          partially active
    |
    +-- IoHwAb              active for button/LED/sensor demo
    +-- IoIf                RX indication, RX value read, and TX confirmation drafts
    +-- Management/ComM     draft requested/current mode manager
    +-- Services/Scheduler  cyclic scheduler driven by SysTick tick count
    +-- PduR / Com          future idea
    |
    v
MCAL                         active
    +-- Mcu
    +-- Port
    +-- Dio
    +-- Exti
    +-- Usart               draft polling init/write/read path
    +-- Adc                 basic ADC1 polling/non-blocking split
    +-- Spi                 polling byte-level bring-up for SPI1/SPI2
    +-- Can                 draft CAN driver over MCP2515 external controllers
    +-- SysTick             active as 1 ms system tick source
    +-- Nvic
    |
    v
Register Layer
    +-- RCC
    +-- Clock
    +-- GPIO
    +-- SYSCFG
    +-- EXTI
    +-- NVIC
    +-- SysTick
    +-- USART
    +-- ADC
    |
    v
Startup / Vector Table
    |
    v
STM32F411 Hardware
```

Current source layout keeps stable public module names while grouping files physically:

```text
src/register/type    register data types
src/register/src     register access functions
src/register/cfg     register constants/common addresses

src/mcal/type        MCAL public data types
src/mcal/src         MCAL driver implementation
src/mcal/cfg         MCAL configuration objects

src/bsw/cfg          generated-style BSW config objects
src/bsw/management   management modules such as ComM
```

## Current Active Runtime Flow

The code path currently compiled and exercised by `main.rs` is still a MCP2515/CAN debug loop, but CAN physical bring-up is now parked.
The next architecture focus is SPI and ADC MCAL cleanup toward AUTOSAR-style APIs.

One-shot initialization still goes through the scheduler service:

```text
main()
    |
    v
scheduler_oneshot_task()
    |
    +-- mcu_init()
    +-- mcu_init_systick_1ms()
    +-- scheduler_init()
    +-- port_init()
    +-- exti_init()
    +-- ioif_init()
    +-- comm_init()
    +-- usart_init()
    +-- adc_init()
    +-- spi_init()
    +-- can_init(&CAN_CONFIG)
```

After one-shot init, the current `main.rs` does not run the normal scheduler loop.
It still contains a small CAN/MCP2515 state machine used for logic analyzer validation:

```text
MCP2515_1 / CAN controller 0
    |
    v
raw MCP2515 TXB0 load + RTS, ID 0x123, payload 00..07
    |
    v
CAN bus through TJA1050 transceivers
    |
    v
MCP2515_2 / CAN controller 1
    |
    v
poll CANINTF
    |
    +-- RX0IF/RX1IF clear: keep waiting
    |
    +-- RX0IF/RX1IF set:
          read RXB0D0/RXB1D0
          compare payload
          clear matching RX flag
          raw MCP2515 TXB0 response, ID 0x321, payload 55
```

Current CAN checkpoint:

```text
SPI register access to both MCP2515 modules works.
MCP2515_1 accepts header/data/RTS.
After RTS, MCP2515_1 reports TXB0CTRL = 0x18 and TEC = 24.
MCP2515_2 remains configured correctly but does not set RX flags.
The remaining issue is treated as physical CAN/no-ACK bring-up, not the next software architecture priority.
```

The earlier application scheduler flow is still documented below as the intended BSW/application direction:

```text
Custom Reset handler
    |
    v
main()
    |
    +-- initialize clock through MCAL Mcu
    +-- initialize SysTick 1 ms tick through MCAL Mcu
    +-- configure PA0 and PD12..PD15 through MCAL Port
    +-- configure PA0 -> EXTI0 through MCAL Exti
    +-- initialize scheduler runtime state
    +-- initialize IoIf and ComM through scheduler one-shot init
    +-- request APP_GPIO FULL_COMMUNICATION
    |
    v
button interrupt on PA0
    |
    v
EXTI0_IRQHandler in startup vector table
    |
    v
MCAL EXTI interrupt dispatcher
    |
    v
registered callback enters IoHwAb button module
    |
    v
IoHwAb increments BUTTON_COUNT
    |
    v
IoHwAb calls IoIf RxIndication for PDU 0x100
    |
    v
IoIf marks the RX PDU indication as active
    |
    v
1 ms scheduler runnable reads button value through IoIf RX
    |
    v
App LED runnable writes LED single/group state through IoIf TX PDU IDs
    |
    v
IoIf maps TX PDU IDs to IoHwAb LED or LED group requests
    |
    v
IoHwAb maps LED requests to MCAL Dio
    |
    v
IoIf records TX confirmation for the PDU
```

ComM now gates the GPIO demo from scheduler runnables:

```text
scheduler 10 ms runnable
    |
    +-- comm_mainfunction()

scheduler app runnables
    |
    +-- comm_getcurrentcommode(GPIO)
    |
    +-- if FULL_COMMUNICATION:
          run IoIf RX/TX LED demo logic
```

Current demo hardware mapping:

| Logical role | STM32 pin | Current layer |
|---|---:|---|
| User button | PA0 | Port + Exti + Dio mapping |
| Yellow LED | PD12 | IoIf TX -> IoHwAb LED -> Dio -> GPIO |
| Orange LED | PD13 | IoIf TX -> IoHwAb LED -> Dio -> GPIO |
| Red LED | PD14 | IoIf TX -> IoHwAb LED -> Dio -> GPIO |
| Blue LED | PD15 | IoIf TX -> IoHwAb LED -> Dio -> GPIO |
| USART2 TX | PA2 | Port AF7 -> MCAL Usart -> USART2 |
| USART2 RX | PA3 | Port AF7 -> MCAL Usart -> USART2 |
| LM35 sensor draft | PB0 / ADC1_IN8 | Port analog -> MCAL Adc -> IoHwAb Sensor -> IoIf RX |

Current ADC sensor flow:

```text
scheduler 10 ms runnable
    |
    v
iohwab_sensor_mainfunction()
    |
    +-- IDLE: start ADC conversion for configured sensor channel
    |
    +-- CONVERTING: check EOC once, read DR only when conversion is complete
    |
    +-- COMPLETE: keep latest raw value for IoIf/App
    |
    v
temperature app
    |
    v
ioif_read_rx_value(0x101, &mut raw)
    |
    v
IoHwAb Sensor returns cached latest ADC value
```

The ADC path is intentionally non-blocking. The scheduler runnable does not wait in a loop for conversion completion.

## Current Build Status

The project currently passes:

```text
cargo check --target thumbv7em-none-eabihf
```

`target/` build output is ignored through the root `.gitignore`.

## Important Design Rules

### 1. Application must not touch registers

Application should not call:

```rust
GPIOA
GPIOD
BSRR
MODER
ODR
IDR
```

Application should use logical APIs such as:

```rust
Dio_WriteChannel(Dio_ChannelType::LedRed, Dio_LevelType::HIGH);
```

Later:

```rust
IoHwAb_SetLed(LedId::Red, LedState::On);
```

Current demo routes normal LED writes through IoIf TX:

```rust
ioif_write_tx_state(0x200, IoIf_OutputType::STD_ON);
ioif_write_tx_state(0x203, IoIf_OutputType::STD_OFF);
ioif_write_tx_state(0x200, IoIf_OutputType::TOGGLE);
```

Current demo also routes grouped LED writes through IoIf TX group PDUs:

```rust
ioif_write_tx_group_state(0x300, 0b1100);
ioif_write_tx_group_state(0x301, 0b0011);
```

The button count path is also routed through IoIf RX:

```text
main.rs -> IoIf read API -> IoHwAb button state
```

IoIf TX currently has separate config structs for single-channel TX PDUs and group TX PDUs. Both use the same `ioif_txconfirmation()` entry point.

TX confirmation currently records the command result (`IOIF_E_OK` or `IOIF_E_NOT_OK`). It is not an output-state table. If IoIf needs to report whether a LED is currently ON or OFF after a toggle, that should be tracked separately.

ComM currently models communication mode management only:

```text
comm_requestcommode(user, requested_mode)
    -> requested mode table
comm_mainfunction()
    -> current mode table
comm_getcurrentcommode(network)
    -> current mode
```

ComM is now active through scheduler runnables as a mode gate.

SysTick is active as the scheduler time base:

```text
register::systick::systick_init(core_clock_hz, tick_hz)
mcal::mcu::mcu_init_systick_1ms()
mcal::mcu::mcu_get_system_tick_count()
```

`SysTick_Handler` dispatches to the MCAL Mcu tick handler and must return quickly.

Shared state guideline:

```text
Small interrupt-shared flags/counters use atomics.
Read-only configuration uses const tables.
Pointer-sized callback storage uses AtomicUsize.
```

### 2. Register layer only maps hardware

The register layer contains:

- Base addresses
- Register block structs
- Low-level read/write helper functions
- Bit manipulation helpers

It should not contain application logic.

### 3. MCAL owns driver behavior

MCAL modules implement APIs such as:

```rust
Port_Init()
Dio_WriteChannel()
Dio_ReadChannel()
Exti_Init()
```

### 4. Configuration should drive initialization

Like AUTOSAR, hardware mapping should live in config objects:

```rust
PORT_CONFIG
DIO_CHANNEL_CONFIG
EXTI_CONFIG
```

Driver code should not hardcode board-specific pins.

## Why Not Use HAL/PAC for MCAL?

The project intentionally avoids HAL/PAC for driver logic to learn how MCAL works internally.

We may still use external crates only for CPU helpers:

```rust
cortex_m::asm::nop()
cortex_m::asm::dsb()
cortex_m::asm::isb()
```

GPIO/RCC/EXTI/NVIC access is defined from the STM32F411 Reference Manual.
USART access is also being added manually for the first USART draft.

## Future Direction

```text
GPIO + EXTI demo
    |
    v
IoHwAb button/LED adapter
    |
    v
IoIf RX indication for button event
    |
    v
IoIf TX confirmation for LED output
    |
    v
ComM requested/current mode management
    |
    v
SysTick-driven cyclic scheduler
    |
    v
RTE/App runnable split
    |
    v
USART as Virtual Bus
    |
    v
UsartIf logical PDU wrapper
    |
    v
ADC sensor abstraction through IoHwAb/IoIf
    |
    v
SPI1/SPI2 MCP2515 bring-up
    |
    v
CAN driver draft over MCP2515
    |
    v
PduR / Com / CanIf direction
```

USART can still be used as a virtual transport to simulate PDU flow while the real CAN path is being matured.

Current USART TX direction:

```text
Scheduler/App draft -> UsartIf TxPduId -> MCAL USART2 async TX -> USART2 IRQ
```

Current TX confirmation path:

```text
USART2 TC interrupt -> MCAL USART -> UsartIf TxConfirmation
```

Current USART RX direction:

```text
Scheduler/App draft -> UsartIf StartOfReception saves upper buffer -> MCAL USART2 RX stream
USART2 RXNE interrupt -> MCAL USART pushes byte into RX ring buffer
Scheduler 5 ms runnable -> UsartIf RX processing pops ring bytes into saved upper buffer
```

USART RX is currently a simple delimiter/buffer-length test on top of a MCAL ring buffer. A later transport/protocol layer can add stronger framing such as length fields, CRC, queues, or routing through PduR.

Current SPI direction:

```text
MCAL SPI config -> Spi_Init(&SPI_CONFIG)
    |
    +-- deselect onboard SPI sensor by forcing PE3 high
    +-- initialize SPI1 as master
    +-- initialize SPI2 as master
```

The PE3 step is board-specific for STM32F411 Discovery.
It protects SPI1 MISO from the onboard SPI sensor during external loopback tests.

SPI architecture decision:

```text
The existing byte-level SPI helpers are hardware-tested and should be kept.
They should become internal/helper functions, not the final public AUTOSAR-like SPI API.
The public SPI driver should move toward Channel, Job, Sequence, SetupEB, SyncTransmit, AsyncTransmit, and MainFunction_Handling.
```

Current MCP2515 direction:

```text
MCAL external MCP2515 config
    |
    +-- MCP2515_1 CS through Dio_ChannelType::Mcp2515Cs_1
    +-- MCP2515_2 CS through Dio_ChannelType::Mcp2515Cs_2
    +-- MCP2515_1 INT through optional Dio_ChannelType::mcp2515Int_1
    +-- MCP2515_2 INT through optional Dio_ChannelType::mcp2515Int_2
    +-- MCP2515_1 SPI channel through SPINumberType::SPI1
    +-- MCP2515_2 SPI channel through SPINumberType::SPI2
    |
    v
MCP2515 driver
    |
    +-- uses MCAL SPI byte-level transfer helper
    +-- uses MCAL Dio to control chip select
    |
    v
MCP2515 registers
```

Architectural note:

The SPI MCAL now has a first AUTOSAR-like public API draft.
It models Channel, Job, Sequence, IB, EB, and synchronous transmit while still using the proven polling byte helper internally.

Target direction:

```text
Spi Channel  -> configured data buffer/frame
Spi Job      -> chip-select controlled transfer
Spi Sequence -> ordered jobs submitted to the SPI driver
```

For now, MCP2515 is allowed to use the byte-level SPI helper directly so the external CAN controller can stay parked independently from the SPI API refactor.

Current CAN direction:

```text
Can_ConfigType
    |
    +-- controllers map controller_id -> mcp2515_device_id
    +-- hardware objects map HOH/HTH/HRH -> controller_ref + MCP TX/RX buffer
    |
    v
Can_Init()
    |
    +-- reset each MCP2515
    +-- write 500 kbps bit timing for 8 MHz oscillator
    +-- leave controllers STOPPED in MCP2515 configuration mode
    |
    v
Can_SetControllerMode(START)
    |
    +-- switch MCP2515 to NORMAL mode
    |
    v
Can_Write(HTH, PDU)
    |
    +-- check TXREQ
    +-- write SID/DLC
    +-- write payload
    +-- RTS selected TX buffer
```

CAN architecture decision:

```text
MCP2515 remains useful as an external-controller experiment.
The main CAN driver direction should move to native STM32 bxCAN when STM32F407 hardware is available.
That will better match AUTOSAR CAN MCAL expectations than an SPI-attached external CAN controller.
```

The current MCP2515 500 kbps timing is written as:

```text
CNF3 = 0x01
CNF2 = 0x98
CNF1 = 0x00
```

Because MCP2515 register auto-increment goes upward, the driver writes these bytes starting at `CNF3 = 0x28`.
