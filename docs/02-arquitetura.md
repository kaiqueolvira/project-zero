# 02 · Arquitetura e decisões

## Ideia central: duas trilhas

Esperar o kernel ficar pronto para testar programas travaria o projeto por anos. Então:

- **Trilha principal (fases 1 a 5):** bibliotecas e APIs em modo usuário. Desenvolvidas e testadas no Windows, comparando com o comportamento real, e rodando também no Linux.
- **Trilha K (K1 a K4):** kernel próprio, em máquina virtual QEMU.

As duas se ligam pela **camada de plataforma**:

```text
   programa Win32 (.exe)
          |
   DLLs compatíveis (L2 a L8)
          |
   plataforma: arquivos, memória, threads, tempo, vídeo
      |                        |
   backend Linux          backend kernel próprio
```

No Linux, o carregador procura as DLLs do sistema na pasta `system32` ao lado do binário.

Nenhuma DLL chama o sistema hospedeiro diretamente. Trocar de backend não pode exigir mudança acima dessa linha.

## Decisões propostas

| # | Decisão | Motivo | Estado |
|---|---|---|---|
| 1 | Rust, com assembly só onde for inevitável | Segurança de memória; funciona sem sistema operacional | Fixa |
| 2 | Só x86-64 no início | Reduz a superfície de teste | Proposta |
| 3 | Licença dupla: MIT ou Apache-2.0, à escolha de quem usa | Bem liberal, e a Apache cobre patentes | Fixa |
| 4 | Não se basear em Wine, ReactOS ou similares, nem para consulta | Código 100% próprio | Fixa |
| 5 | Linux como primeiro hospedeiro das DLLs | Permite rodar um `.exe` sem kernel próprio | Proposta |
| 6 | Identidade visual própria | Compatibilidade não exige copiar aparência | Fixa |
| 7 | Codinome Basculante | O nome final precisa de busca de marca | Provisória |
| 8 | DLLs acima da `kernel32` e os utilitários são arquivos PE nossos, em `sistema/`, que só usam a `kernel32` | O mesmo arquivo roda no Linux, no kernel próprio e no Windows, onde é comparado com o original | Proposta |

As decisões 3 e 4 têm um custo assumido: tudo é escrito do zero, então o caminho até um sistema usável é bem mais longo.

## Estrutura de pastas prevista

```text
docs/            este conjunto de documentos
specs/<ID>/      spec, experimentos e exceções de cada parte
crates/formatos/ F01 a F10, sem dependência de sistema
crates/plataforma/
crates/dlls/     uma por DLL compatível
sistema/         DLLs em arquivo: ucrtbase, vcruntime140; e os utilitários `.exe` (workspace à parte, sem biblioteca padrão)
ferramentas/     geradores de tabelas
kernel/          trilha K
testes/          testes diferenciais e resultados de referência
```

As pastas de código nascem junto com a primeira parte que precisar delas.

## O que significa "1 para 1"

Uma parte é 1 para 1 quando, para a mesma entrada, produz o mesmo resultado que o Windows, inclusive nos erros, dentro do escopo da sua spec. Vale para comportamento, nunca para código, nome ou aparência. A medida é o teste diferencial com **zero divergências**, e o relatório diz quantos casos foram comparados e o que ficou de fora.

## Como testar

1. **Unidade:** cada requisito `R<n>` da spec tem teste.
2. **Diferencial:** o mesmo programa de teste roda no Windows e na nossa implementação; comparam-se retorno, código de erro e efeitos.
3. **Fuzzing:** obrigatório em todo leitor de formato, pois recebe dado não confiável.
4. **Programas reais:** uma lista curta de aplicativos open source, que cresce a cada fase.

Resultado de referência registra a versão exata do Windows. Quando versões divergem, a spec diz qual seguimos.
