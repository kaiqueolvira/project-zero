# N02 · DLLs em arquivo: busca, ligação e avisos

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32` (`modulos.rs`, `imagem.rs`) |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01, N04, A01, A02 |

## Objetivo
Um programa que traz as próprias DLLs roda no Linux: as mesmas DLLs são escolhidas, na mesma ordem, com os mesmos avisos, retornos e códigos de erro que no Windows.

## Fora do escopo desta etapa
Manifestos e montagens lado a lado, redirecionamento por `.local`, nomes de API set além de `api-ms-win-core-*`, recursos dentro das DLLs, listar os módulos do processo e carregar DLL de rede. DLLs do próprio Windows além da `kernel32` são partes separadas.

## Fontes
- "Dynamic-Link Library Search Order", "Dynamic-Link Library Entry-Point Function", "PE Format" e as páginas das funções citadas, Microsoft Learn.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Experimentos em `testes/programas`: `dll.c`, `dlls.c`, `dll_cpp.cpp`, `dlls_cpp.cpp` e `fraco.c`, no Windows 11 Pro 10.0.26300, em 22/12/2026.

## Comportamento
### Nomes
- **R1** Espaços no fim são ignorados, e `/` vale `\`. Sem ponto no último trecho, acrescenta `.DLL`, em maiúsculas, como aparece depois em `GetModuleFileNameW`. Um ponto no fim é retirado e quer dizer "sem extensão".
- **R2** Nome sem pasta que é igual ao de um módulo já carregado devolve esse módulo, venha de onde vier. Com caminho completo, o caminho todo precisa ser igual. Assim, dois arquivos de mesmo nome em pastas diferentes podem conviver.
- **R3** O caminho informado tem a caixa em que foi pedido, não a do disco.

### Busca
- **R4** Ordem comum: pasta do programa, pasta de `SetDllDirectoryW`, pastas do sistema, pasta atual, `PATH`. Nome relativo com pasta (`sub\x`, `.\x`) é somado a cada uma delas.
- **R5** `SetDllDirectoryW` com pasta, ou com texto vazio, tira a pasta atual da busca. Nulo volta ao normal. A pasta não precisa existir.
- **R6** Com a opção 8 e nome com pasta, a pasta da DLL pedida toma o lugar da do programa ao buscar o que ela usa.
- **R7** As opções 0x100 a 0x1000 trocam a ordem comum por: pasta da DLL, pasta do programa, pastas de `AddDllDirectory`, sistema, cada uma se pedida. 0x100 exige caminho completo (87), salvo se a DLL já estiver carregada. `SetDefaultDllDirectories` escolhe as que valem quando nenhuma é dada. 0x2000 tira a pasta atual.
- **R8** Opções acima de 0xffff, ou a 8 junto com as de busca: 87. A opção 4: 15700.
- **R9** `AddDllDirectory`: pasta relativa dá 87, ausente dá 2.

### Carga
- **R10** Erros: nome nulo ou vazio, ou arquivo no segundo argumento, 87; não achada, ela ou uma de que depende, 126; função ausente em uma dependência, 127; arquivo que não é programa ou é de 32 bits, 193; pasta, 5; entrada que recusou, 1114. Nada do que a carga trouxe fica na memória.
- **R11** Uma DLL encaminhada (`outra.nome` ou `outra.#5`) é trazida quando o símbolo é pedido e fica enquanto ficar quem encaminhou.
- **R12** `GetProcAddress`: nome ausente 127, número ausente 182, zero 87, módulo desconhecido 126. Nulo é o programa. Nomes diferenciam maiúsculas; função só com número não é achada por nome.
- **R13** Com a opção 1, a DLL fica na memória sem ligar nem avisar, e pedidos seguintes devolvem a mesma. Um `.exe` pedido como DLL se comporta igual.
- **R14** Com 2 ou 0x40, o arquivo vira dados, e o handle tem o bit 0 ligado; com 0x20, vira imagem sem execução, com o bit 1 ligado. Eles não contam como módulos (126). Ausente: 2.
- **R15** Programa que não pode começar termina com 0xc0000135 (falta DLL), 0xc0000139 (falta função) ou 0xc0000142 (entrada recusou), sem executar nada dele.

### Contagem
- **R16** Cada carga soma um uso; `FreeLibrary` tira um. Sem uso, a DLL sai, junto com as que só ela usava, inclusive em ciclo. DLL ligada ao programa ou fixada nunca sai, e soltá-la dá certo.
- **R17** `GetModuleHandleEx` soma um uso, salvo com a opção 2; a 1 fixa.

### Avisos
- **R18** Chegada (1): primeiro as DLLs usadas, depois quem usa. Saída (0): ordem inversa. O terceiro argumento é diferente de zero para as DLLs do programa na chegada e para todas no fim do processo.
- **R19** Quem recusa a chegada ainda recebe a saída, menos se o programa estiver começando.
- **R20** Threads: a entrada (2) segue a ordem de carga; a saída (3), a inversa da chegada. Não há aviso de entrada para as threads que já existiam. `DisableThreadLibraryCalls` dá certo, mas não tem efeito em DLL com variáveis por thread.
- **R21** Em cada DLL, as funções do diretório TLS vêm antes da entrada, com o terceiro argumento zero. As do programa vêm depois de todas as DLLs, em qualquer aviso. No fim da thread ou do processo, os avisos de `Fls` vêm antes de todos.
- **R22** Exceção não tratada dentro da entrada encerra o processo com o código dela, mesmo que quem chamou `LoadLibrary` tenha tratador.
- **R23** Cada DLL com variáveis por thread recebe um índice próprio, e as threads que já existem ganham a sua cópia.

## Escolhas nossas, provisórias
- A `kernel32` não é um arquivo: o handle dela não aponta para cabeçalhos PE. Programa que os lê direto não funciona.
- Só existe a `kernel32` como DLL do sistema; outra DLL do Windows conta como não achada.
- Quando falta uma função nossa, a mensagem lista todas as que faltam.
- No fim do processo, se outra thread estiver presa em um aviso, esperamos 200 ms e seguimos; no Windows, ela já teria sido encerrada.

## Critérios de aceite
- [x] `dlls.c`, nas doze partes, com saída idêntica à do Windows, com o programa em duas bases.
- [x] Exceções de C++ entre programa e DLL, e DLL ligada no primeiro uso (`dlls_cpp.cpp`), com saída idêntica.
- [ ] Manifestos.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
