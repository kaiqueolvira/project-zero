/* Compara RtlVirtualUnwind com informações de pilha sorteadas, no formato documentado. */
#include "excecoes.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static u64 sorte = 88172645463325252ull;
static u32 sortear(u32 n) { sorte ^= sorte << 13; sorte ^= sorte >> 7; sorte ^= sorte << 17; return (u32)(sorte >> 20) % n; }
static _Alignas(4096) u8 imagem[65536];
static _Alignas(16) u64 pilha[1 << 18];
#define CODIGO 0x1000
#define DADOS 0x8000
#define TAMANHO 0x100
static int n; static u16 codigos[256];
static void por(u32 posicao, u32 op, u32 info) { codigos[n++] = (u16)(posicao | op << 8 | info << 12); }
static u32 escrever(u32 onde, u32 versao, u32 opcoes, u32 prologo, u32 quadro) {
    u8 *p = imagem + onde;
    p[0] = (u8)(versao | opcoes << 3); p[1] = (u8)prologo; p[2] = (u8)n; p[3] = (u8)quadro;
    memcpy(p + 4, codigos, n * 2);
    return onde + 4 + (n + 1) / 2 * 4;
}
/* Códigos em ordem decrescente de posição, como o formato exige. */
/* `completo` 0 é a função mãe de uma encadeada; 1, uma encadeada; 2, uma solta. */
static u32 prologo(u32 *quadro, int completo) {
    static const u8 todos[] = {3, 5, 6, 7, 12, 13, 14, 15}, sem_rbp[] = {3, 3, 6, 7, 12, 13, 14, 15};
    u32 posicao = 60 + sortear(20), inicio = posicao;
    n = 0; *quadro = 0;
    int usa = completo && sortear(3) == 0;
    const u8 *regs = usa ? sem_rbp : todos;  /* rbp é o quadro: não pode mudar antes de ser usado */
    for (u32 i = sortear(3); i--; posicao -= 3) switch (sortear(4)) {
        case 0: por(posicao, 4, regs[sortear(8)]); codigos[n++] = (u16)sortear(200); break;
        case 1: { u32 v = sortear(2000) * 8; por(posicao, 5, regs[sortear(8)]); codigos[n++] = (u16)v; codigos[n++] = (u16)(v >> 16); break; }
        case 2: por(posicao, 8, 6 + sortear(10)); codigos[n++] = (u16)sortear(100); break;
        case 3: { u32 v = sortear(500) * 16; por(posicao, 9, 6 + sortear(10)); codigos[n++] = (u16)v; codigos[n++] = (u16)(v >> 16); break; }
    }
    if (usa) { *quadro = 5 | sortear(16) << 4; por(posicao, 3, 0); posicao -= 4; }
    switch (sortear(4)) {
        case 0: por(posicao, 2, sortear(16)); posicao -= 4; break;
        case 1: por(posicao, 1, 0); codigos[n++] = (u16)(17 + sortear(3000)); posicao -= 7; break;
        case 2: { u32 v = (17 + sortear(9000)) * 8; por(posicao, 1, 1); codigos[n++] = (u16)v; codigos[n++] = (u16)(v >> 16); posicao -= 7; break; }
    }
    for (u32 i = sortear(6); i--; posicao -= 2) por(posicao, 0, todos[sortear(8)]);
    if (completo == 2 && sortear(8) == 0) por(0, 10, sortear(2));
    return inicio;
}
static u64 soma;
static void juntar(u64 v) { soma = (soma ^ v) * 0x100000001b3ull; soma ^= soma >> 29; }
/* Endereços da pilha e da imagem viram distâncias, para não depender de onde o programa ficou. */
static u64 relativo(u64 v) {
    if (v - (u64)pilha < sizeof pilha) return 0x10000000 + v - (u64)pilha;
    if (v - (u64)imagem < sizeof imagem) return 0x20000000 + v - (u64)imagem;
    return v;
}
static void caso(u32 tipo, u32 rip, struct funcao *f, int falar) {
    struct contexto c;
    void *dados = (void *)1, *trata; u64 quadro = 1, onde[32];
    memset(&c, 0, sizeof c); memset(onde, 0, sizeof onde);
    for (int i = 0; i < 16; i++) { c.r[i] = 0x1111 * (i + 1); c.xmm[i][0] = i; c.xmm[i][1] = i * 7; }
    c.r[4] = (u64)(pilha + 40000 + sortear(1000) * 2);
    c.r[5] = c.r[4] + sortear(64) * 16;
    c.rip = (u64)imagem + rip;
    trata = RtlVirtualUnwind(tipo, (u64)imagem, c.rip, f, &c, &dados, &quadro, onde);
    soma = 1469598103934665603ull;
    for (int i = 0; i < 16; i++) { juntar(relativo(c.r[i])); juntar(relativo(c.xmm[i][0])); juntar(relativo(c.xmm[i][1])); }
    for (int i = 0; i < 32; i++) juntar(relativo(onde[i]));
    for (int i = 0; falar > 1 && i < 32; i++) if (onde[i]) printf("  onde %d %llx\n", i, relativo(onde[i]));
    juntar(relativo(quadro)); juntar(relativo(c.rip)); juntar(relativo((u64)trata)); if (trata) juntar(relativo((u64)dados));
    if (falar) printf("rip +%x rsp %llx rbp %llx quadro %llx trata %llx soma %016llx\n", rip - f->inicio, relativo(c.r[4]), relativo(c.r[5]), relativo(quadro), relativo((u64)trata), soma);
}
static void preencher(void) { for (u32 i = 0; i < sizeof pilha / 8; i++) pilha[i] = 0x5000000000ull + i; }

int main(int argc, char **argv) {
    /* `desenrolar de ate` mostra por inteiro os casos dessa faixa. */
    int de = argc > 2 ? atoi(argv[1]) : -1, ate = argc > 2 ? atoi(argv[2]) : -1;
    preencher();
    printf("tamanho %d\n", (int)sizeof(struct contexto));
    u64 total = 0;
    for (int k = 0; k < 6000 || k < ate; k++) {
        u32 quadro, versao = 1, opcoes = (u32[]){0, 0, 1, 2, 3}[sortear(5)];
        memset(imagem + CODIGO, 0x90, TAMANHO);
        struct funcao *f = (struct funcao *)(imagem + 0x100);
        *f = (struct funcao){CODIGO, CODIGO + TAMANHO, DADOS};
        int encadeia = sortear(6) == 0;
        u32 tam = prologo(&quadro, encadeia ? 1 : 2);
        u32 fim = escrever(DADOS, versao, encadeia ? 4 : opcoes, tam, quadro);
        if (encadeia) {
            struct funcao mae = {CODIGO, CODIGO + 0x80, DADOS + 0x400};
            memcpy(imagem + fim, &mae, 12);
            u32 q2, t2 = prologo(&q2, 0);
            fim = escrever(DADOS + 0x400, 1, opcoes, t2, quadro ? quadro : q2);
        }
        u32 trata = 0x2000 + k % 256; memcpy(imagem + fim, &trata, 4);
        /* Epílogo verdadeiro na parte final do código. */
        u8 *e = imagem + CODIGO + 0xc0, *p = e;
        switch (sortear(6)) {
            case 0: memcpy(p, "\x48\x83\xc4\x28", 4); p += 4; break;
            case 1: memcpy(p, "\x48\x81\xc4\x00\x01\x00\x00", 7); p += 7; break;
            case 2: memcpy(p, "\x48\x8d\x65\x10", 4); p += 4; break;
            case 3: memcpy(p, "\x48\x8d\xa5\x00\x01\x00\x00", 7); p += 7; break;
        }
        for (u32 i = sortear(5); i--;) switch (sortear(4)) {
            case 0: *p++ = 0x5b; break; case 1: *p++ = 0x5f; break; case 2: *p++ = 0x41; *p++ = 0x5e; break; case 3: *p++ = 0x5d; break;
        }
        switch (sortear(9)) {
            case 0: case 1: *p++ = 0xc3; break;
            case 2: *p++ = 0xf3; *p++ = 0xc3; break;
            case 3: memcpy(p, "\xe9\x00\x10\x00\x00", 5); break;          /* salto para fora */
            case 4: memcpy(p, "\xeb\x02", 2); break;                      /* salto curto para dentro */
            case 5: memcpy(p, "\x48\xff\x25\x00\x00\x00\x00", 7); break;  /* salto por ponteiro, com prefixo */
            case 6: memcpy(p, "\xff\x25\x00\x00\x00\x00", 6); break;
            case 7: memcpy(p, "\x48\xff\xe0", 3); break;
            case 8: memcpy(p, "\xc2\x10\x00", 3); break;
        }
        u32 rip; switch (sortear(4)) { case 0: rip = sortear(tam + 2); break; case 1: rip = 0xc0 + sortear((u32)(p - e) + 1); break; case 2: rip = 0xc0; break; default: rip = 0x90; }
        if (k >= de && k < ate) {
            printf("caso %d info", k); for (u32 i = 0; i < fim - DADOS && i < 80; i++) printf(" %02x", imagem[DADOS + i]);
            printf(" | codigo"); for (int i = 0; i < 24; i++) printf(" %02x", e[i]);
            if (encadeia) { printf(" | mae"); for (int i = 0; i < 40; i++) printf(" %02x", imagem[DADOS + 0x400 + i]); }
            puts("");
        }
        caso(sortear(4), CODIGO + rip, f, k >= de && k < ate ? 2 : k < 400);
        total = total * 31 + soma;
        if (k % 100 == 99) printf("ate %d: %016llx\n", k, total);
    }
    u64 base = 0; struct funcao *f = RtlLookupFunctionEntry((u64)main + 1, &base, 0);
    printf("tabela %d %d\n", f && f->inicio + base <= (u64)main + 1 && f->fim + base > (u64)main, base != 0);
    printf("ausente %d\n", RtlLookupFunctionEntry(16, &base, 0) == 0);
    return 0;
}
