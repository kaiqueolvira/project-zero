# F02 · Executável PE (leitura)

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/pe.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não. Só foram lidos cabeçalhos e tabelas, nunca instruções |
| Depende de | nada |

## Objetivo
Ler de um `.exe`, `.dll` ou `.sys` tudo o que um carregador (N01) precisa: cabeçalhos, seções, exportações, importações e relocações.

## Fora do escopo
Carregar na memória, recursos (F03), assinatura digital, metadados .NET, TLS e tabelas de exceção. Executáveis de 16 bits são recusados.

## Fontes
- "PE Format", Microsoft Learn. Os campos foram escritos de conhecimento prévio dela e **falta conferir com a página na revisão**; o layout foi validado por E1 e E2.

## Comportamento

Números em little-endian. "Endereço" é sempre relativo à base da imagem.

- **R1** O arquivo começa com `MZ`. Em 0x3C está a posição da assinatura `PE\0\0`. Sem uma delas, é erro.
- **R2** Seguem 20 bytes: máquina (2), quantidade de seções (2), 12 bytes ignorados, tamanho do cabeçalho opcional (2) e características (2).
- **R3** O cabeçalho opcional começa com 0x10B (32 bits) ou 0x20B (64 bits). Outro valor é erro.

| Campo | 32 bits | 64 bits |
|---|---|---|
| Entrada | 16 | 16 |
| Base | 28, 4 bytes | 24, 8 bytes |
| Alinhamento na memória / no arquivo | 32 / 36 | 32 / 36 |
| Tamanho da imagem / dos cabeçalhos | 56 / 60 | 56 / 60 |
| Subsistema / opções de DLL | 68 / 70 | 68 / 70 |
| Quantidade de diretórios, no máximo 16 | 92 | 108 |
| Diretórios: endereço e tamanho | 96 | 112 |

- **R4** Depois do cabeçalho opcional vêm as seções, de 40 bytes: nome (8), tamanho na memória, endereço, tamanho no arquivo, posição no arquivo, 12 bytes ignorados e opções.
- **R5** Um endereço menor que o tamanho dos cabeçalhos é a própria posição no arquivo. Os demais são resolvidos pela seção que os contém. Endereço sem dados no arquivo é erro.
- **R6** Exportações (diretório 0): em 16 estão primeiro ordinal, quantidade de funções, quantidade de nomes e os endereços das tabelas de funções, nomes e índices. Função com endereço zero não existe. Um ordinal pode ter vários nomes.
- **R7** Exportação cujo endereço cai dentro do próprio diretório é encaminhada: ali está o texto `DLL.Nome`.
- **R8** Importações (diretório 1): descritores de 20 bytes, com lista de nomes em 0, nome da DLL em 12 e lista de endereços em 16, usada se a primeira for zero. Termina no descritor sem DLL ou sem lista.
- **R9** Cada item da lista tem 4 ou 8 bytes. Com o bit mais alto ligado, é ordinal nos 16 bits baixos. Senão, aponta para uma dica de 2 bytes seguida do nome. Zero encerra.
- **R10** Importações tardias (diretório 13): descritores de 32 bytes, com opções em 0, nome da DLL em 4 e lista de nomes em 16. Com o bit 0 das opções desligado, os endereços são absolutos.
- **R11** Relocações (diretório 5): blocos com página (4), tamanho total (4) e itens de 2 bytes, com tipo nos 4 bits altos e deslocamento nos 12 baixos. Tipo 0 é preenchimento.
- **R12** Há limite de 65.536 funções, 1.048.576 nomes, 1.048.576 importações e 4.096 bytes por texto, para um arquivo hostil não consumir memória sem fim.

## Experimentos
- **E1** `pe_windows.py estrutura`: os 7.329 arquivos de `System32`, `drivers` e `SysWOW64` comparados com o `llvm-readobj`, somando 1.179.046 importações. Sem divergência; quatro DLLs de 16 bits são recusadas pelos dois.
- **E2** `pe_windows.py carregador`: 3.724 DLLs de 64 bits, 432.957 buscas por nome e ordinal. O endereço bate com o `GetProcAddress` em todas. As 4.916 encaminhadas não entraram na conferência.

## Dúvidas abertas
- Tolerâncias do carregador real com arquivos malformados: alinhamentos incomuns e seções sobrepostas. É trabalho da N01.
- Conferência independente das exportações encaminhadas e das relocações.

## Critérios de aceite
- [x] Lê todos os executáveis do sistema de teste.
- [x] Exportações iguais às do carregador.
- [ ] Teste para cada requisito (faltam R10 com endereço absoluto e R12).
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte conferida
- [ ] Revisão feita por uma pessoa
