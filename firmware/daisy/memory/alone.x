/* A program in the chip's own flash, without the bootloader. */
MEMORY
{
    FLASH (rx)  : ORIGIN = 0x08000000, LENGTH = 128K
    /* AXI SRAM */
    HEAP  (rwx) : ORIGIN = 0x24000000, LENGTH = 512K
}

INCLUDE common.x
