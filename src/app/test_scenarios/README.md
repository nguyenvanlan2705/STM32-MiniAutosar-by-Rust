# Manual Hardware Test Scenarios

This folder keeps board-level test loops that should not live directly in `main.rs`.

Select the active scenario in `mod.rs`:

```rust
pub const ACTIVE_TEST: TestScenario = TestScenario::SpiInterruptiblePreempt;
```

Current scenarios:

```text
spi_async_eb.rs
    Replays the SPI2 EB async checkpoint using SPI_SEQUENCE_2.

spi_priority_queue.rs
    Queues SPI_SEQUENCE_1, SPI_SEQUENCE_2, and SPI_SEQUENCE_3 to observe Job priority ordering.

spi_interruptible_preempt.rs
    Starts SPI_SEQUENCE_0. A gated Job0 test notification queues SPI_SEQUENCE_3, so the scheduler
    can verify preemption only after Job0 completes without affecting other scenarios.

spi_cancel.rs
    Queues SPI_SEQUENCE_2 and cancels it before Spi_MainFunction_Handling() activates it.
    Expected result is SPI_SEQ_CANCELLED and SPI_IDLE.

adc_sw_polling_convert.rs
    Runs ADC group 0 as a software-triggered polling conversion on PB0 / ADC1_IN8.
    Watch last_raw_value, completed_count, and failed_count in the debugger.
    PB0 to GND should read near 0; PB0 to 3.3 V should read near 4095.

adc_sw_polling_stop.rs
    Tests ADC_BUSY -> Stop -> ADC_IDLE and verifies that the registered result buffer survives Stop.
    Also checks null SetupResultBuffer, Start without a buffer, and null ReadGroup failure paths.
    Expected final counters: passed_count = 12 and failed_count = 0.

can_internal_loopback.rs (STM32F407 only)
    Resets and initializes native bxCAN1 in silent internal-loopback mode.
    Sends standard ID 0x123 with payload 01 02 03 04 05 06 07 08, checks TX completion,
    reads FIFO0, and compares the complete received frame.
    No transceiver or CANH/CANL wiring is required. PB8/CAN1_RX must have a defined recessive
    level; the current Port config enables its internal pull-up.
    Expected debugger value: BXCAN1_LOOPBACK_TEST_RESULT = 1.

can_mcal_api.rs (STM32F407 only, active by default)
    Tests the MCAL-facing Can_Init, Can_SetControllerMode, Can_Write, runtime mailbox state,
    polling TX confirmation and mailbox reuse, FIFO reception, FMI-to-HRH mapping, and STOP
    cleanup/abort behavior. It also covers null pointers, invalid controller/HTH/direction/DLC/ID,
    invalid transitions, and three-mailbox exhaustion.
    No transceiver is required. Expected debugger value: CAN_MCAL_TEST_RESULT = 1.
```

`main.rs` should stay small:

```text
init common runtime
call app::test_scenarios::run_active_test()
```
