/* A program that the Daisy bootloader copies into fast memory and starts. */
MEMORY
{
    /* AXI SRAM, called FLASH because cortex-m-rt puts the program there. The bootloader allows
       480 KB; the first half is for the program and the second for the heap. */
    FLASH (rwx) : ORIGIN = 0x24000000, LENGTH = 256K
    HEAP  (rwx) : ORIGIN = 0x24040000, LENGTH = 256K
}

INCLUDE common.x
