MEMORY
{
    /* DTCM, the fastest: stack and statics */
    RAM (rwx) : ORIGIN = 0x20000000, LENGTH = 128K
    /* The audio hardware reads and writes here by itself, so it is not cached (src/memory.rs). */
    DMA (rwx) : ORIGIN = 0x30000000, LENGTH = 288K
}

_heap_start = ORIGIN(HEAP);
_heap_size = LENGTH(HEAP);

SECTIONS
{
    /* the name that daisy-embassy gives its audio buffers */
    .sram1_bss (NOLOAD) : ALIGN(4)
    {
        *(.sram1_bss .sram1_bss.*);
        . = ALIGN(4);
    } > DMA
}
