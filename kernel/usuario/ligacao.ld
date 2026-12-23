/* Programa em endereço fixo, com uma permissão por trecho. */
ENTRY(inicio)
PHDRS
{
    codigo PT_LOAD FLAGS(5);
    leitura PT_LOAD FLAGS(4);
    dados PT_LOAD FLAGS(6);
}
SECTIONS
{
    . = 0x400000;
    .text : { *(.text .text.*) } :codigo
    . = ALIGN(4096);
    .rodata : { *(.rodata .rodata.*) } :leitura
    .eh_frame : { *(.eh_frame .eh_frame.*) } :leitura
    . = ALIGN(4096);
    .data : { *(.data .data.*) *(.got .got.*) } :dados
    .bss : { *(.bss .bss.*) *(COMMON) } :dados
    /DISCARD/ : { *(.comment) *(.note*) *(.gnu*) }
}
