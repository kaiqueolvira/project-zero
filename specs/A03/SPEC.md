# A03 · Memória e módulos

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32` (`memoria.rs`, `mapas.rs`, `vizinhos.rs`, `recursos.rs`, `modulos.rs`) e `crates/plataforma` (`paginas.rs`) |
| Analista | sessão assistida por IA, 23/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01, N02, N04 |

## Objetivo
Programas reservam, protegem, consultam e compartilham memória, mapeiam arquivos, e consultam módulos e recursos com os mesmos retornos e códigos de erro do Windows.

## Fora do escopo desta etapa
- `VirtualAlloc2`, `MapViewOfFile3`, `GetWriteWatch`, páginas grandes e `CreateFileMapping` com `SEC_IMAGE`.
- Memória e módulos de **outro** processo. Toolhelp (`CreateToolhelp32Snapshot`) fica para junto das consultas de processos; o comportamento já foi medido.
- Arquivos de idioma à parte (`.mui`) e `UpdateResource`.
- A DLL `psapi.dll`: só existem as formas `K32*`, da `kernel32`.

Carga de DLLs e busca de função estão na [N01](../N01/SPEC.md).

## Fontes
- "Memory Management Functions", "Memory Protection Constants", "File Mapping", "Process Status API", "Resource Functions", "Process Security and Access Rights" e páginas das funções citadas, Microsoft Learn; números de idioma de [MS-LCID]; formato `.res` de "Resource File Formats".
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Experimentos no Windows 11 Pro 10.0.26300, em 23/12/2026: `memoria.c`, `memoria_protecao.c`, `memoria_sorteio.c`, `mapas.c`, `acesso.c`, `modulos.c` e `recursos.c`, em `testes/programas`. Só entrada e saída foram observadas.

## Comportamento
### Reservar e soltar
- **R1** Reserva começa em múltiplo de 64 KB e o fim é arredondado para página. Dar memória arredonda o começo para página. A sobra até completar 64 KB aparece como livre, mas ninguém mais a recebe.
- **R2** Erro 87: tamanho zero, endereço abaixo de 0x10000, fim acima de 0x7fffffff0000, tipo ou proteção inválidos. Erro 487: reservar sobre o que já existe, dar memória fora de uma reserva. Erro 1455: passar do limite de memória.
- **R3** Dar memória de novo mantém o conteúdo e troca a proteção.
- **R4** `MEM_RESET` (0x80000) só considera as páginas inteiras dentro do trecho. `MEM_RESET_UNDO` dá erro 170 se alguma não foi desprezada. Sobre módulo, os dois dão erro 1224.

### Proteção
- **R5** Valem 1, 2, 4, 0x10, 0x20 e 0x40; com guarda (0x100), todas menos a 1; 0x200, todas menos a 1; 0x400, só com 2 e 4. 8 e 0x80 (cópia) só valem em vistas e módulos.
- **R6** 0x200 e 0x400 pertencem à **reserva**: pedidos depois são ignorados, e nela toda página os mostra, sem a guarda. Com 0x400 na reserva, pedir execução dá erro 87.
- **R7** Numa reserva comum, pedir 0x400 mantém a guarda que a página já tinha; se ela estava sem acesso, vale a da reserva.
- **R8** `VirtualProtect` devolve a proteção antiga da primeira página. Proteção malformada: erro 87 sem mexer em `antiga`. Trecho inválido: `antiga` vira 1.

### Guarda
- **R9** O primeiro acesso lança 0x80000001 e tira a guarda só daquela página.
- **R10** Gravar onde a página não aceitaria nem sem a guarda é falha comum (0xc0000005), e a guarda fica. Exceção: página que ainda está como nasceu, com memória dada junto com a reserva.
- **R11** A pilha cresce tocando a guarda, e `VirtualQuery` mostra as três partes dela.

### Mapeamentos
- **R12** `CreateFileMapping`: erro 87 para proteção inválida; 5 se o handle do arquivo não dá o acesso; 1006 para arquivo vazio; 8 para maior que o arquivo quando ele não pode crescer; 193 para pasta e canais. Quando pode gravar, o arquivo cresce.
- **R13** Nome que já existe devolve outro handle do mesmo objeto com erro 183; se for de outro tipo, erro 6. O nome some quando o último **handle** fecha, mesmo com vistas abertas.
- **R14** A proteção da vista sai do acesso pedido: só cópia, 8; com gravação, 4; com leitura, 2; com execução, a versão executável; nada disso, 1. O que o mapeamento não permite dá erro 5.
- **R15** Vistas do mesmo mapeamento veem as mudanças umas das outras. Página de cópia mostra 8 até ser gravada e 4 depois.
- **R16** Em `SEC_RESERVE`, dar memória numa vista vale para todas.
- **R17** Diminuir ou recriar um arquivo com mapeamento aberto: erro 1224.
- **R18** `SetFilePointer` sem a parte alta só aceita posição de até 32 bits: acima, erro 87 e a posição não muda. Posição que termina em 0xffffffff é sucesso com erro 0.

### Copiar e conferir
- **R19** `ReadProcessMemory` copia tudo ou devolve erro 299, com zero bytes contados. `WriteProcessMemory` grava também em página de código protegida, mas não em página só de leitura: erro 998.
- **R20** Permissões exigidas do handle de processo: mexer na memória, 8; ler, 0x10; gravar, 0x28; consultar, 0x1000; módulos, 0x1010. Falta de permissão: erro 5. Pedir 0x400, ou 0x28, inclui 0x1000. `OpenProcess` com acesso zero: erro 5.

### Módulos
- **R21** `K32EnumProcessModules` lista o programa primeiro e os outros na ordem de carga. Se não couber, dá certo assim mesmo e informa o tamanho total. O filtro 1 (32 bits) dá certo com lista vazia e erro 299.
- **R22** `K32GetModuleInformation` precisa de 24 bytes, senão erro 122. Módulo zero é o programa, e a base volta zero. Módulo desconhecido: erro 6.
- **R23** Nomes cortados terminam em zero, sem erro, e o retorno é o tamanho do espaço; no caminho do programa pedido com módulo zero, um a menos. Espaço zero: `BaseNameW` devolve 0 sem erro, `BaseNameA` dá 87 e `FileNameEx`, 122.
- **R24** Abrir como dados um arquivo que já está carregado devolve o próprio módulo e conta mais um uso.

### Recursos
- **R25** Nomes são procurados em maiúsculas; um nome gravado em minúsculas nunca é achado. `#` seguido de número vale o número, lido até onde der, com 32 bits; acima de 65.535, ou sem nada depois do `#`, erro 87.
- **R26** Erros: 1812 sem recursos, 1813 tipo, 1814 nome, 1815 idioma.
- **R27** Pedir um idioma procura ele, o neutro da mesma língua e o sem idioma. Pedir um código sem língua, como 0, 0x400 ou 0x800, procura esse valor, as línguas preferidas da thread (R69 da [A06](../A06/SPEC.md)) e o primeiro que houver.
- **R28** O handle do recurso aponta para o registro de 16 bytes dentro do módulo. `LoadResource` devolve o endereço do conteúdo, `LockResource` o repete e `FreeResource` devolve 0.
- **R29** As listagens seguem a ordem do arquivo. Se a função do programa mandar parar, erro 15106, qualquer que seja o que ela anotou. Listar idiomas com sucesso zera o erro. Nas formas `W`, tipo e nome voltam como o programa os passou; nas `A`, já traduzidos.

## Diferenças conhecidas
- **D1** Depois de `MEM_RESET`, o Windows recusa desfazer (erro 170) se a página foi usada nesse meio tempo. Aqui desfazer dá certo, com o conteúdo intacto. O sorteio mostrou uma linha assim em 12 sementes.
- **D2** `SEC_IMAGE` dá sempre erro 193.
- **D3** Objetos com nome só são vistos dentro do processo.
- **D4** As funções com processo recusam um filho com erro 5, mesmo que o handle permita.
- **D5** Guarda posta por `VirtualProtect` em memória do heap ou da pilha não é vigiada.
- **D6** `VirtualLock` anota as páginas presas, mas não simula a cota (erro 1453).
- **D7** `MEM_WRITE_WATCH` é aceito, sem `GetWriteWatch`.
- **D8** O idioma do usuário sai de `LC_ALL`, `LC_MESSAGES` ou `LANG`, pela tabela da [A06](../A06/SPEC.md); sem nada conhecido, inglês.
- **D9** Texto de 8 bits é UTF-8, e não a página 1252 (ver [A06](../A06/SPEC.md)). Os testes não comparam letras acentuadas nas formas `A`.
- **D10** Nossa `kernel32` não é um arquivo: não tem recursos, e o tamanho e a entrada informados não são reais.

## Critérios de aceite
- [x] `memoria.c`, `mapas.c`, `acesso.c`, `modulos.c` e `recursos.c`: saída idêntica em todos os modos.
- [x] `memoria_protecao.c`: 551 linhas de combinações de proteção da reserva, da página e pedida, sem diferença.
- [x] `memoria_sorteio.c`: 12 sorteios de 4 mil operações, sem outra diferença além da D1; quatro ficam na suíte.
- [x] Recursos de arquivo estragado nunca são lidos fora do módulo.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
