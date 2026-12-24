/* Kernel em endereço fixo, na metade alta. Cada trecho começa em página própria,
   para receber só as permissões de que precisa. */
ENTRY(entrada_kernel)
PHDRS
{
    codigo PT_LOAD FLAGS(5);
    leitura PT_LOAD FLAGS(4);
    dados PT_LOAD FLAGS(6);
}
SECTIONS
{
    . = 0xffffffff80000000;
    .text : { *(.text .text.*) } :codigo
    . = ALIGN(4096);
    .rodata : { *(.rodata .rodata.*) } :leitura
    .eh_frame : { *(.eh_frame .eh_frame.*) } :leitura
    . = ALIGN(4096);
    .data : { *(.data .data.*) *(.got .got.*) } :dados
    .bss : { *(.bss .bss.*) *(COMMON) } :dados
    fim_do_nucleo = .;
    /DISCARD/ : { *(.comment) *(.note*) *(.gnu*) }
}
