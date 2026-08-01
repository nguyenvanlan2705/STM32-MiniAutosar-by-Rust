# SPI Draft

SPI is the current transport used to bring up external SPI devices and to test AUTOSAR-like SPI Channel/Job/Sequence behavior.

The earlier hardware test used SPI1 master and SPI2 slave loopback.
The current config uses three SPI instances as masters:

```text
SPI1 = master for MCP2515_1
SPI2 = master for MCP2515_2
SPI3 = master test path for priority/preempt validation
```

## Files

```text
src/register/type/spi_type.rs       SPI register block and SPI instance type
src/register/src/spi.rs             low-level SPI register access
src/mcal/spi/spi_type.rs            AUTOSAR-like SPI public config and enum types
src/mcal/spi/spi.rs                 AUTOSAR-like SPI public API draft
src/mcal/spi/spi_internal.rs        internal polling byte/state helpers
src/mcal/spi/spi_internal_type.rs   internal SPI helper types
src/mcal/cfg/spi_cfg.rs             generated-style SPI config and runtime tables
```

## AUTOSAR Alignment Note

The SPI implementation now has two layers:

```text
Public AUTOSAR-like API:
    Spi_Init()
    Spi_SetupEB()
    Spi_WriteIB()
    Spi_ReadIB()
    Spi_SyncTransmit()
    Spi_GetStatus()

Internal bring-up helpers:
    spi_master_transfer_byte()
    spi_master_start_to_transfer()
    spi_master_receive_byte()
    spi_slave_start_to_preload()
    spi_slave_receive_byte()
```

The byte-level helper path is kept because it is hardware-tested and still used by the MCP2515 bring-up code.
The public SPI API is now moving toward AUTOSAR Channel, Job, Sequence, IB, and EB concepts.

Current decision:

```text
Keep the proven byte-level SPI functions as internal helpers.
Expose new development through AUTOSAR-like public APIs.
Do not route MCP2515 through the new sequence API until the sync path is stable on hardware.
```

AUTOSAR SPI introduces these main concepts:

```text
Channel  -> data unit/buffer configuration
Job      -> one chip-select controlled transfer using one or more channels
Sequence -> ordered group of jobs submitted to the SPI driver
```

The internal helper layer still contains instance-level APIs such as:

```rust
spi_master_transfer_byte()
spi_master_start_to_transfer()
spi_master_receive_byte()
spi_slave_start_to_preload()
spi_slave_receive_byte()
```

Those APIs are useful for learning and board bring-up, but should not be the final public SPI API surface.
The public API draft currently includes:

```text
Spi_Init()
Spi_SetupEB()
Spi_WriteIB()
Spi_ReadIB()
Spi_SyncTransmit(sequence)
Spi_ASyncTransmit(sequence)
Spi_MainFunction_Handling()
Spi_SetAsyncMode(mode)
Spi_Cancel(sequence)
Spi_GetJobResult()
Spi_GetSequenceResult()
```

For now, MCP2515 uses the byte-level SPI helper directly. This keeps CAN controller bring-up separate from the SPI API refactor.

Recommended source split:

```text
src/mcal/spi/spi.rs                 public AUTOSAR-like SPI API
src/mcal/spi/spi_type.rs            public AUTOSAR-like SPI types
src/mcal/spi/spi_internal.rs        internal polling/state-machine helpers
src/mcal/spi/spi_internal_type.rs   internal helper types
src/register/src/spi.rs             register-level SPI access
```

If the project keeps one file during learning, still keep the distinction clear in comments/sections:

```text
Public API
Internal helpers
Register access belongs outside MCAL
```

## Current Pin Mapping

SPI1 master for MCP2515_1:

```text
PA4 -> SPI1 software NSS GPIO placeholder
PA5 -> SPI1_SCK  AF5
PA6 -> SPI1_MISO AF5
PA7 -> SPI1_MOSI AF5
```

SPI2 master for MCP2515_2:

```text
PB12 -> SPI2 software NSS GPIO placeholder
PB13 -> SPI2_SCK  AF5
PB14 -> SPI2_MISO AF5
PB15 -> SPI2_MOSI AF5
```

SPI3 master test path:

```text
PA15 -> SPI3 software NSS GPIO placeholder
PB3  -> SPI3_SCK  AF6
PB4  -> SPI3_MISO AF6
PB5  -> SPI3_MOSI AF6
```

Note: On STM32F411, `PA15/PB3/PB4` can overlap with debug/JTAG-related functions depending on debug configuration. Verify the board/debug setup before using SPI3 on those pins.

Current MCP2515 wiring:

```text
SPI1 PA5  -> MCP2515_1 SCK
SPI1 PA7  -> MCP2515_1 SI
SPI1 PA6  <- MCP2515_1 SO
PA4       -> MCP2515_1 CS
PA8       <- MCP2515_1 INT

SPI2 PB13 -> MCP2515_2 SCK
SPI2 PB15 -> MCP2515_2 SI
SPI2 PB14 <- MCP2515_2 SO
PB12      -> MCP2515_2 CS
PA9       <- MCP2515_2 INT

CANH/CANL connect between the two MCP2515/TJA1050 modules.
Common GND is recommended.
```

## Board-Specific SPI1 Note

On STM32F411 Discovery, the onboard SPI sensor shares the SPI1 bus pins.
Its chip-select pin is `PE3`.

If `PE3` is not kept high, the onboard sensor can drive `SPI1_MISO` and corrupt the loopback test, especially after a full power cycle.

The project therefore defines:

```rust
Dio_ChannelType::OnboardSpiSensorCs
```

and maps it to:

```text
PE3
```

`Spi_Init()` sets this channel high before enabling the configured SPI hardware units:

```rust
dio_writechannel(Dio_ChannelType::OnboardSpiSensorCs, Dio_LevelType::HIGH);
```

This is not SPI hardware NSS. It is a board-level chip-select line used to deselect the onboard sensor.

## Current Init Flow

```text
main()
    |
    +-- port_init()
    |
    +-- Spi_Init(&SPI_CONFIG)
            |
            +-- set PE3 high to deselect onboard SPI sensor
            +-- set MCP2515_1, MCP2515_2, and SPI3 CS high
            +-- store SPI_CONFIG_PTR
            +-- iterate SPI_CONFIG.hw_unit_configs
            +-- enable SPI peripheral clock
            +-- configure master mode
            +-- configure baud rate prescaler
            +-- configure 8-bit/16-bit frame format
            +-- configure MSB/LSB first
            +-- configure Motorola/TI frame mode
            +-- configure software/hardware NSS mode
            +-- enable or disable SPI interrupt
            +-- enable SPI peripheral
            +-- initialize channel/job/sequence results
            +-- set SPI global status to IDLE
```

## Current AUTOSAR-Like SPI Config

The current generated-style config models:

```text
Hardware units:
    SPI1 master
    SPI2 master
    SPI3 master

Channels:
    SPI1_CHANNEL_CMD   IB, length 1
    SPI1_CHANNEL_ADDR  IB, length 1
    SPI1_CHANNEL_DATA  IB, length 8
    SPI2_CHANNEL_CMD   EB, length 1
    SPI2_CHANNEL_ADDR  EB, length 1
    SPI2_CHANNEL_DATA  EB, length 8
    SPI3_CHANNEL_CMD   IB, length 1
    SPI3_CHANNEL_ADDR  IB, length 1
    SPI3_CHANNEL_DATA  IB, length 8

Jobs:
    SPI_JOB_0 -> SPI1 channels, CS Mcp2515Cs_1 active LOW, priority 1
    SPI_JOB_1 -> SPI2 channels, CS Mcp2515Cs_2 active LOW, priority 2
    SPI_JOB_2 -> SPI3 channels, CS Spi3Cs active LOW, priority 3

Sequences:
    SPI_SEQUENCE_0 -> SPI_JOB_0, then SPI_JOB_1, interruptible
    SPI_SEQUENCE_1 -> SPI_JOB_0
    SPI_SEQUENCE_2 -> SPI_JOB_1
    SPI_SEQUENCE_3 -> SPI_JOB_2
```

`IB` channels use MCAL-owned internal buffers:

```text
Spi_WriteIB(channel, tx_data)
Spi_SyncTransmit(sequence)
Spi_ReadIB(channel, rx_data)
```

`EB` channels store application-provided source/destination pointers:

```text
Spi_SetupEB(channel, src_ptr, dest_ptr, length)
Spi_SyncTransmit(sequence)
```

`Spi_SyncTransmit()` is synchronous and polling-backed.
It uses the known-good blocking `spi_master_transfer_byte()` helper internally.

`Spi_ASyncTransmit()` is non-blocking at API level.
It queues a sequence and returns. `Spi_MainFunction_Handling()` advances the active sequence as a state machine:

```text
queue sequence
activate sequence
start job and assert CS
start one byte
poll byte completion
save RX into EB/IB buffer
advance byte/channel/job/sequence
deassert CS when job completes
remove sequence from queue when sequence completes
```

The current async backend still uses polling register checks internally, but it does not block the scheduler in a wait loop.

## Interruptible Sequence Checkpoint

AUTOSAR SPI job priority belongs to the Job, not the Sequence.
The current scheduler therefore treats a sequence's priority as the priority of its next job according to `runtime.job_index`.

Current interruptible rule:

```text
Only one sequence is active at a time.
Other submitted sequences stay queued/pending.
Preemption is checked only after a job completes and CS is deasserted.
No preemption is allowed in the middle of a byte, channel, or active job.
If active sequence is interruptible:
    compare active next-job priority with queued next-job priorities
    switch only if queued next-job priority is higher
```

Current preempt test:

```text
spi_interruptible_preempt scenario starts SPI_SEQUENCE_0
SPI_SEQUENCE_0 = Job0(priority 1) -> Job1(priority 2)
test-gated Job0 notification calls Spi_ASyncTransmit(SPI_SEQUENCE_3)
SPI_SEQUENCE_3 = Job2(priority 3)

Expected runtime order:
    SPI_SEQUENCE_0.Job0
    SPI_SEQUENCE_3.Job2
    SPI_SEQUENCE_0.Job1
```

Debugger/watch variables in `spi_interruptible_preempt.rs`:

```text
sequence0_done_count
sequence3_done_count
preempt_observed_count
async_done_count
async_failed_count
```

`preempt_observed_count` increments when `SPI_SEQUENCE_3` completes while `SPI_SEQUENCE_0` is still pending.

The preempt notification is a manual-test hook. It is gated by a scenario-local flag so other scenarios using `SPI_JOB_0` do not accidentally queue `SPI_SEQUENCE_3`.

## Manual Test Scenarios

`main.rs` now stays small and only initializes the common runtime before selecting one manual hardware test:

```text
main()
    scheduler_oneshot_task()
    comm_requestcommode(APP_GPIO, FULL_COMMUNICATION)
    app::test_scenarios::run_active_test()
```

The active test is selected in:

```text
src/app/test_scenarios/mod.rs
```

Current SPI scenarios:

```text
spi_async_eb.rs
    Replays the SPI2 EB async checkpoint using SPI_SEQUENCE_2.

spi_priority_queue.rs
    Queues SPI_SEQUENCE_1, SPI_SEQUENCE_2, and SPI_SEQUENCE_3 to observe next-Job priority ordering.

spi_interruptible_preempt.rs
    Starts SPI_SEQUENCE_0 and uses a gated Job0 notification to queue SPI_SEQUENCE_3.
    Verifies preemption only after Job0 completes.

spi_cancel.rs
    Queues SPI_SEQUENCE_2 and cancels it before Spi_MainFunction_Handling() activates it.
    Expected result is SPI_SEQ_CANCELLED and SPI_IDLE.
```

## Cancel and Async Mode Checkpoint

`Spi_SetAsyncMode()` is intentionally narrow for now:

```text
SPI_ASYNC_MODE_POLLING   -> SPI_E_OK
SPI_ASYNC_MODE_INTERRUPT -> SPI_E_NOT_OK
```

The interrupt backend is not implemented yet, so accepting interrupt mode would leave async sequences pending without a runnable backend.

`Spi_Cancel()` currently supports canceling queued sequences and active sequences when no byte transfer is in progress:

```text
queued but not active:
    remove from queue
    reset runtime
    set sequence result to SPI_SEQ_CANCELLED
    update global status from queue state

active with byte_state == IDLE:
    deassert current job CS
    remove from queue
    reset runtime
    set sequence result to SPI_SEQ_CANCELLED
    update global status from queue state

active with byte_state == STARTED:
    return SPI_E_NOT_OK
```

The current manual cancel test covers the queued-before-active case.

Current error-handling rule:

```text
Before BUSY:
    return SPI_E_NOT_OK without changing runtime state

After BUSY but before CS active:
    mark sequence/job failed as applicable, set global status back to IDLE

After CS active:
    deassert CS, mark channel/job/sequence failed, set global status back to IDLE
```

## Older SPI Loopback Test Flow

```text
SPI2 slave preload byte 0xAA
    |
    v
SPI1 master transfers byte 0x55
    |
    +-- SPI1 receives 0xAA from SPI2 MISO
    |
    +-- SPI2 receives 0x55 from SPI1 MOSI
```

Current APIs:

```rust
spi_master_transfer_byte(SPI1, data)
spi_slave_preload_byte(SPI2, data)
spi_slave_ready_to_receive(SPI2)
spi_slave_receive_byte(SPI2)
```

`spi_master_transfer_byte()` is named as a transfer because SPI is full-duplex.
Every master clock sends one bit and receives one bit at the same time.

Slave APIs are kept separate for readability during the loopback test:

```text
preload slave TX data
wait until slave RXNE is set
read slave RX data
```

## Current MCP2515 Bring-Up Flow

MCP2515 is modeled as an external MCAL component and currently uses two GPIO-controlled chip selects:

```text
MCP2515_1 CS  -> Dio_ChannelType::Mcp2515Cs_1
MCP2515_1 INT -> optional Dio_ChannelType::mcp2515Int_1
MCP2515_1 SPI -> SPINumberType::SPI1

MCP2515_2 CS  -> Dio_ChannelType::Mcp2515Cs_2
MCP2515_2 INT -> optional Dio_ChannelType::mcp2515Int_2
MCP2515_2 SPI -> SPINumberType::SPI2
```

Current MCP2515 init is owned by `can_init(&CAN_CONFIG)`:

```text
for each configured CAN controller:
    reset MCP2515
    write MCP2515 CNF registers for baudrate
    set MCP2515 to CONFIGURATION mode
    mark CAN controller STOPPED
```

`main.rs` switches controllers to NORMAL mode with:

```text
can_setcontrollermode(controller_id, CAN_T_START)
```

To verify mode, read `CANCTRL` or `CANSTAT`:

```text
CANCTRL & 0xE0 should be 0x80 in configuration mode
CANSTAT & 0xE0 should be 0x80 in configuration mode
CANCTRL & 0xE0 should be 0x00 in normal mode
CANSTAT & 0xE0 should be 0x00 in normal mode
```

`READ_STATUS` instruction `0xA0` is not the same as reading the `CANSTAT` register.
`READ_STATUS` returns quick RX/TX buffer flags. A value of `0x00` means no quick RX/TX event is pending.
To inspect the MCP2515 operation mode, use normal register read on `CANSTAT = 0x0E` or `CANCTRL = 0x0F`.

## Important Lessons

SPI is not like UART.

UART RX can receive data whenever the remote side sends bytes.
SPI slave cannot send by itself. The master must generate SCK.

For a slave to return meaningful data on MISO, the slave transmit register must be loaded before the master clocks the frame.

Software NSS only changes internal SPI behavior. It does not create a physical chip-select frame on the wire.
If a test requires frame boundaries, use a real GPIO CS or hardware NSS.

For loopback debugging:

```text
Check CPOL/CPHA on both sides.
Check bit order on both sides.
Check that the logic analyzer uses the same SPI mode.
Check that MISO is not shared with another active device.
Do not trust the first frame after reset until the slave has been preloaded and stale RX/OVR state is cleared.
```

## Current Status

```text
SPI1 and SPI2 are configured as polling masters.
MCP2515_1 and MCP2515_2 register access works through SPI byte-level commands.
MOSI/MISO/SCK/CS are visible on the logic analyzer.
Power-cycle instability was improved by deselecting the onboard SPI sensor through PE3.
The byte-level SPI path is considered hardware-proven enough to use as the base for a SPI AUTOSAR refactor.
AUTOSAR-like `Spi_Init`, `Spi_SetupEB`, `Spi_WriteIB`, `Spi_ReadIB`, `Spi_SyncTransmit`, `Spi_ASyncTransmit`, and `Spi_MainFunction_Handling` now exist as the public SPI API draft.
`Spi_SetAsyncMode` and `Spi_Cancel` are now implemented for the current polling async backend.
`Spi_ASyncTransmit(SPI_SEQUENCE_2)` with SPI2 EB channels has been hardware-tested successfully.
The current active manual test is selected through `src/app/test_scenarios/mod.rs`.
MCP2515 CAN frame bring-up is paused because the remaining failure is on the CAN physical/ACK side.
```

## Next Work

```text
Use the manual test scenarios as the SPI checkpoint archive.
Return to ADC AUTOSAR-style API cleanup next.
Only after the SPI API is stable, reconnect MCP2515 through transaction/job/sequence style SPI calls.
```
