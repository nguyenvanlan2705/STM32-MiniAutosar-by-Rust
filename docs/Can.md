# CAN MCAL Bring-up

## Purpose

The active CAN direction is the native bxCAN1 controller on STM32F407. The older
two-controller MCP2515 path is retained as an external-controller draft and historical
bring-up reference.

## STM32F407 Native bxCAN Checkpoint

The native register layer currently provides:

```text
CAN1/CAN2 controller register maps
shared CAN1 filter register block
APB1 clock enable and peripheral reset
Initialization/Normal/Sleep mode requests and acknowledgement polling
bit-timing and silent/loopback test-mode configuration
filter bank mode, scale, FIFO, value/mask, and activation control
three TX mailbox selection, header/data loading, and TXRQ control
RQCP/TXOK/ALST/TERR status decoding
FIFO0/FIFO1 pending count, frame read, and FIFO release
```

The hand-written register structures contain compile-time size and offset checks. This
prevents a reserved-field error from silently moving volatile accesses to the wrong address.

Current CAN1 Port mapping:

```text
PB8 -> CAN1_RX, AF9, internal pull-up
PB9 -> CAN1_TX, AF9
```

The pull-up on PB8 is required for the current development setup without an external
transceiver. Without it, PB8 floated low, bxCAN observed a dominant RX level, and mode
synchronization could not complete. With a powered transceiver that always drives RXD,
the production Port configuration may use no internal pull after hardware validation.

### Hardware-validated silent loopback

The manual scenario is:

```text
src/app/test_scenarios/can_internal_loopback.rs
```

It performs:

```text
enable and reset CAN1
-> request Initialization and wait for INAK = 1
-> PCLK1 16 MHz, BRP 2, TS1 13, TS2 2, SJW 1
-> 500 kbit/s, 87.5% sample point
-> select SILENT_LOOPBACK
-> configure bank 0 as 32-bit mask, accept-all, FIFO0
-> request Normal and wait for INAK = 0
-> send standard ID 0x123, DLC 8, data 01 02 03 04 05 06 07 08
-> require successful TX completion
-> read FIFO0 and compare ID, format, DLC, and all data bytes
```

The scenario has been validated on STM32F407 with:

```text
BXCAN1_LOOPBACK_TEST_RESULT = 1 (Passed)
```

No CAN transceiver, CANH/CANL connection, or 120-ohm termination is required for internal
loopback. The scenario lives outside MCAL so test orchestration and debugger observables do
not become production driver state.

Next native-CAN direction:

```text
move initialization parameters into generated-style CAN configuration
-> expose the native controller through AUTOSAR Can_Init/Can_SetControllerMode/Can_Write
-> polling TxConfirmation and RxIndication
-> normal mode with an external transceiver and a second CAN node
-> bus-off/error handling
-> CAN interrupts after polling behavior is stable
```

## External MCP2515 Draft

The earlier CAN work is a bring-up path for two external MCP2515 CAN controllers.

It is intentionally focused on validating:

```text
STM32 SPI1 -> MCP2515_1
STM32 SPI2 -> MCP2515_2
MCP2515_1 CAN TX -> CAN bus -> MCP2515_2 CAN RX
MCP2515_2 CAN TX response -> CAN bus
```

The code is not yet a complete AUTOSAR CAN stack. It remains an MCAL CAN driver draft.

## Files

```text
src/mcal/type/can_type.rs          CAN public types and config structs
src/mcal/cfg/can_cfg.rs            generated-style CAN config
src/mcal/src/can.rs                CAN driver draft
src/mcal/external/mcp2515_type.rs  MCP2515 register/type definitions
src/mcal/external/mcp2515.rs       MCP2515 SPI command helpers
src/mcal/cfg/mcp2515_cfg.rs        MCP2515 device config
src/app/test_scenarios/            board-level hardware test flows
```

## Current Hardware Mapping

Controller mapping:

```text
CAN controller 0 -> MCP2515_1 -> SPI1
CAN controller 1 -> MCP2515_2 -> SPI2
```

SPI mapping:

```text
MCP2515_1:
PA4 -> CS
PA5 -> SPI1_SCK
PA6 -> SPI1_MISO
PA7 -> SPI1_MOSI
PA8 -> INT input

MCP2515_2:
PB12 -> CS
PB13 -> SPI2_SCK
PB14 -> SPI2_MISO
PB15 -> SPI2_MOSI
PA9 -> INT input
```

CAN bus wiring:

```text
MCP2515_1 CANH <-> MCP2515_2 CANH
MCP2515_1 CANL <-> MCP2515_2 CANL
GND common is recommended even when using TJA1050 modules
```

The modules currently used include MCP2515 plus TJA1050 transceiver and an 8 MHz crystal.

## CAN Config

Current CAN controller config:

```text
controller_id 0 -> MCP2515_1 -> 500 kbps
controller_id 1 -> MCP2515_2 -> 500 kbps
```

Current hardware object config:

```text
HOH 0: HTH0, controller 0, TXB0
HOH 1: HRH0, controller 0, RXB0
HOH 2: HTH1, controller 1, TXB0
HOH 3: HRH1, controller 1, RXB0
```

`controller_id` is the MCAL CAN controller id.
`mcp2515_device_id` maps that CAN controller to the physical MCP2515 device.
`controller_ref` inside a HOH points to the CAN controller id, not directly to an MCP device.

## MCP2515 Bit Timing

For 500 kbps with an 8 MHz MCP2515 oscillator, the current config is:

```text
CNF3 = 0x01
CNF2 = 0x98
CNF1 = 0x00
```

Important register-write detail:

```text
CNF3 = 0x28
CNF2 = 0x29
CNF1 = 0x2A
```

The MCP2515 auto-increments register addresses upward during a multi-byte write.
Therefore the code writes starting at `CNF3`, with bytes ordered:

```text
[CNF3, CNF2, CNF1] = [0x01, 0x98, 0x00]
```

Do not write three bytes starting at `CNF1 = 0x2A`.
That would write into:

```text
0x2A CNF1
0x2B CANINTE
0x2C CANINTF
```

and leave `CNF2/CNF3` wrong.

## Current Init Flow

`scheduler_oneshot_task()` initializes the platform:

```text
mcu_init()
mcu_init_systick_1ms()
scheduler_init()
port_init()
exti_init()
ioif_init()
comm_init()
usart_init()
adc_init()
spi_init()
can_init(&CAN_CONFIG)
```

`can_init()` currently:

```text
stores CAN_CONFIG pointer
for each CAN controller:
    set state UNINIT
    reset MCP2515
    write MCP2515 bitrate
    set MCP2515 CONFIGURATION mode
    set state STOPPED
mark CAN driver initialized
```

The historical MCP2515 bring-up flow then started both CAN controllers:

```text
can_setcontrollermode(0, CAN_T_START) -> MCP2515_1 NORMAL
can_setcontrollermode(1, CAN_T_START) -> MCP2515_2 NORMAL
```

## Historical MCP2515 Main Bring-Up Flow

Current test direction:

```text
MCP2515_1 sends CAN ID 0x123, payload 00 01 02 03 04 05 06 07
MCP2515_2 polls CANINTF
if RX0IF or RX1IF is set:
    read RX data
    clear the matching RX flag
    if payload matches:
        MCP2515_2 responds CAN ID 0x321, payload 55
```

`request_pending` prevents sending a new request every loop:

```text
request_pending = false -> send one MCP2 request
request_pending = true  -> only poll MCP1 CANINTF
RX handled or timeout   -> request_pending = false
```

This is for logic analyzer validation. It is not the final CAN scheduler architecture.

## MCP2515 Pause Reason

The SPI and MCP2515 register paths were validated:

```text
MCP2515 READ_STATUS responds over MISO.
MCP2515 CANSTAT/CANCTRL register reads work.
Both controllers can be switched to NORMAL mode.
MCP2515_2 RXB0/RXB1 are configured accept-all for the raw test.
```

Observed MCP2515_1 transmit checkpoint after RTS:

```text
MCP1_HEADER_RESULT_DEBUG = 0
MCP1_DATA_RESULT_DEBUG   = 0
MCP1_RTS_RESULT_DEBUG    = 0
MCP1_AFTER_RTS_TXB0CTRL  = 0x18
MCP1_AFTER_RTS_TEC       = 24
```

`TXB0CTRL = 0x18` means:

```text
0x08 TXREQ set
0x10 TXERR set
```

This means MCP2515_1 accepted the TX request and attempted transmission, but the CAN frame was not acknowledged or the physical CAN bus was not valid.

At the same time MCP2515_2 showed:

```text
CANSTAT/CANCTRL normal mode bits = 0
CNF1/CNF2/CNF3 = 0x00/0x98/0x01
RXB0CTRL/RXB1CTRL accept-all
CANINTF = 0
REC = 0
EFLG = 0
```

This suggests MCP2515_2 was configured correctly but did not see the incoming CAN bit stream.
The remaining issue is therefore treated as CAN physical-layer bring-up, not a CAN driver API issue.

MCP2515 physical-bus work remains parked. Native STM32F407 bxCAN is now available and is
the primary development path.

## Logic Analyzer View

With debug variables removed from `main.rs`, the expected SPI traffic is mostly:

```text
MCP2:
READ TXB0CTRL
WRITE TXB0SIDH..DLC
WRITE TXB0D0..data
RTS TXB0

MCP1:
READ CANINTF
READ RXB0D0 or RXB1D0
BIT_MODIFY CANINTF to clear RX flag
WRITE TXB0SIDH..DLC for response
WRITE TXB0D0 = 55
RTS TXB0
```

If `can_write()` returns `CAN_BUSY`, the code may also issue:

```text
BIT_MODIFY TXB0CTRL, mask 0x08, data 0x00
```

This abort helper is bring-up-only recovery for a stuck TXREQ.

## Blocking SPI vs Non-Blocking SPI

The MCP2515 helpers currently use the blocking byte-level SPI helper:

```rust
spi_master_transfer_byte()
```

Changing to non-blocking SPI will not automatically make each CAN frame faster on the wire.
It mainly lets the CPU do other work while the SPI transaction is in progress.

For MCP2515, a useful future direction is transaction-level SPI:

```text
MCP_IDLE
MCP_CS_LOW
MCP_SEND_CMD
MCP_SEND_ADDR
MCP_TRANSFER_DATA
MCP_CS_HIGH
MCP_DONE
```

The important rule is that CS must stay LOW for the whole MCP2515 command.
Do not interleave another MCP transaction until the current one completes.

## MCP2515 Draft Limitations

```text
The older MCP2515 CAN RX test flow has not been integrated into Can_MainFunction_Read.
CAN TX completion is not yet represented as CanIf_TxConfirmation.
Bus-off and error-state handling are not implemented.
MCP2515 INT pins are configured but not yet used as the main RX path.
SPI still uses direct byte-level helpers instead of AUTOSAR Channel/Job/Sequence.
MCP2515 bring-up orchestration is no longer part of the current `main.rs` flow.
MCP2515/TJA1050 physical CAN frame exchange is currently blocked by TXERR/no ACK behavior.
```

## Older MCP2515 Follow-up

```text
Pause MCP2515 physical CAN debugging.
Return to SPI AUTOSAR-style API design using the working SPI polling helper internally.
Return to ADC AUTOSAR-style API design after SPI public API shape is clearer.
Native STM32F407 bxCAN is now the primary CAN driver direction.
Later move RX polling into Can_MainFunction_Read.
Later move TX pending/confirmation handling into Can_MainFunction_Write.
Later add error-state reporting from EFLG/TEC/REC or native CAN ESR/TEC/REC.
```
