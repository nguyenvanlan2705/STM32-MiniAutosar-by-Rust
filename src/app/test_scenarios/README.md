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
```

`main.rs` should stay small:

```text
init common runtime
call app::test_scenarios::run_active_test()
```
