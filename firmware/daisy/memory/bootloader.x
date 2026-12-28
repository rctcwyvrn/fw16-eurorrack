/* A program that the Daisy bootloader copies into fast memory and starts. */
MEMORY
{
    /* AXI SRAM, called FLASH because cortex-m-rt puts the program there. The bootloader allows
       480 KB for the program. What it leaves is for the heap. */
    FLASH (rwx) : ORIGIN = 0x24000000, LENGTH = 352K
    HEAP  (rwx) : ORIGIN = 0x24058000, LENGTH = 160K
}

INCLUDE common.x
