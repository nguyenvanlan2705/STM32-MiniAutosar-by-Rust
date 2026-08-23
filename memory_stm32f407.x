/*
Memory Map for STM32F407
*/
MEMORY
{
    FLASH : ORIGIN = 0x08000000, LENGTH = 1M
    /* SRAM1 (112K) and SRAM2 (16K) form one contiguous 128K region. */
    RAM : ORIGIN = 0x20000000, LENGTH = 128K

    /* Core-coupled RAM is not accessible by DMA. */
    CCMRAM : ORIGIN = 0x10000000, LENGTH = 64K
}
