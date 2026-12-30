# D06 · Leitura de NTFS

| Campo | Valor |
|---|---|
| Estado | rascunho; código em `kernel/comum/src/ntfs.rs`, ligado aos volumes em `volume.rs` |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | D05 |

## Objetivo
Ler os arquivos de um volume NTFS como o Windows os mostra, sem nunca gravar nele.

## Fora do escopo
Gravar (D07). Arquivos cifrados. Seguir atalhos, junções e outros redirecionamentos, entre eles os arquivos que o Windows compacta com `compact /exe`. Conteúdos alternativos de um arquivo, cotas, permissões guardadas no volume, diário de mudanças. Setores que não sejam de 512 bytes. Pastas que diferenciam maiúsculas.

## Fontes
Documentação pública da Microsoft: "Master File Table", `FILE_RECORD_SEGMENT_HEADER`, `ATTRIBUTE_RECORD_HEADER`, `ATTRIBUTE_LIST_ENTRY`, `FILE_NAME`, `STANDARD_INFORMATION` e `MULTI_SECTOR_HEADER`, e a especificação MS-XCA para o LZNT1. As partes que ela não descreve (blocos de nomes, trechos no disco e unidades comprimidas) foram **escritas de conhecimento prévio; falta apontar a fonte de cada uma na revisão**. O `ntfs-3g` foi usado só como programa pronto, para criar discos e calcular somas; o código dele não foi consultado.

## Comportamento
- **R1** Aceita grupos de 512 bytes a 2 MiB e registros de qualquer tamanho válido. Se a tabela de registros não abre, usa a cópia dela.
- **R2** Lê conteúdo guardado no registro, espalhado no disco, com buracos e comprimido. O que passa do ponto já gravado vale zero.
- **R3** Um arquivo pode ter a descrição dividida em vários registros.
- **R4** Os nomes vêm em ordem e são achados sem diferenciar maiúsculas, com a tabela do próprio volume. O nome curto abre o arquivo, mas não aparece na lista.
- **R5** Os arquivos do formato não aparecem na lista, e abri-los dá erro 5.
- **R6** Qualquer mudança é recusada com o erro 19, e o volume fica idêntico, byte a byte.
- **R7** Abrir algo redirecionado dá erro 1920; um arquivo cifrado dá 5.
- **R8** Volume estragado dá erro 1392 e nunca derruba o kernel.

## Dúvidas abertas
- Os erros de R5 a R7 não foram medidos no Windows.
- Um volume que o Windows não desligou direito, ou deixou em hibernação, é lido como está, sem aplicar o diário: pode faltar a última mudança.
- As datas saem em hora universal, e o resto do kernel usa a hora local.

## Critérios de aceite
- [x] Mesmos arquivos e somas que o `ntfs-3g`, em grupos de 512 e de 4096 bytes: arquivos comprimidos, com buracos, muito divididos, nomes com acento e pasta com milhares de itens (`testes/ntfs.py`).
- [x] Espaço livre igual ao que o `ntfs-3g` conta.
- [x] O kernel lê os mesmos volumes, por USB e por disco comum, e o volume não muda (caso `ntfs`).
- [x] Volumes estragados ao acaso não derrubam a leitura (`volume estragar`).
- [ ] Mesmos arquivos e somas que o **Windows**, em um volume feito por ele. **Nunca testado.**
- [ ] Fontes conferidas e spec revisada por uma pessoa.

## Revisão
- [ ] Sem código ou pseudocódigo de terceiros
- [ ] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte ou experimento
