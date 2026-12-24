# A01 · Arquivos, diretórios e caminhos

| Campo | Valor |
|---|---|
| Estado | rascunho, primeira etapa implementada; código em `crates/dlls/kernel32` e `crates/plataforma` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | N01 |

## Objetivo
Um programa de console lê, grava, lista, move e apaga arquivos no Linux com os mesmos retornos e códigos de erro que no Windows.

## Fora do escopo desta etapa
E/S assíncrona, trava de trechos, mapeamento em memória, fluxos alternativos, links, permissões (ACL), nomes curtos 8.3, caminhos de rede, console (ver [A04](../A04/SPEC.md)), vigiar pastas, as versões `A` das funções e alterar datas.

## Fontes
- Páginas das funções citadas, "Naming Files, Paths, and Namespaces", "File path formats on Windows systems" e a descrição pública dos curingas em `FsRtlIsNameInExpression`, Microsoft Learn.
- Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**.
- Experimento: `testes/programas/arquivos.c`, no Windows 11 Pro 10.0.26300, em 22/12/2026.

## Comportamento
### Caminhos
- **R1** Forma completa: `/` vale `\`; barras repetidas contam como uma; `.` some; `..` sobe, sem passar da raiz. A barra final é mantida. `GetLongPathName` está em R43 a R45 da [U06](../U06/SPEC.md).
- **R2** No último trecho, pontos e espaços finais somem. Nos outros, só some um ponto final único: `x.\y` vira `x\y`, mas `x..\y` fica.
- **R3** `nul` é dispositivo em qualquer pasta. `con`, `prn`, `aux`, `com1` a `com9` e `lpt1` a `lpt9` só quando estão sozinhos. Com extensão (`nul.txt`) são arquivos comuns.
- **R4** Maiúsculas e minúsculas não diferenciam nomes, e a caixa gravada é mantida. Se no Linux houver dois nomes que só diferem na caixa, vale o escrito igual; sem ele, qualquer um.
- **R5** Nome vazio: erro 3. Caractere proibido (`< > " | ? * :` e abaixo de 32): 123. Pasta que contém o alvo ausente ou que é arquivo: 3. Alvo ausente: 2. Arquivo seguido de barra: 267.
- **R6** A pasta atual guarda a caixa em que foi pedida.

### Abrir
- **R7** Modos 1 a 5 conforme a documentação. Criar novo sobre existente: 80. Criar sempre ou abrir sempre sobre existente: sucesso com último erro 183. Outros sucessos deixam 0. Esvaziar sem acesso de gravação: 87.
- **R8** Pasta sem a opção 0x02000000: erro 5. Caminho com barra final: 3 se é pasta, 267 se é arquivo ou se o modo criaria, 2 se está ausente.
- **R9** Partilha: o acesso de cada handle precisa ser permitido por todos os outros do mesmo arquivo; senão, 32. Handle sem acesso a dados não participa.
- **R10** Arquivo só leitura recusa gravação e remoção com erro 5.

### Ler e gravar
- **R11** Ler no fim de arquivo dá sucesso com zero bytes; no fim de um canal, erro 109. Falta de acesso: 5.
- **R12** Posição negativa: 131. Passar do fim é permitido, e o vão gravado depois fica zerado.
- **R13** Só com acesso de acrescentar, toda gravação vai para o fim.
- **R14** O dispositivo nulo aceita gravações, lê zero bytes e tem tipo 2.
- **R15** A opção 0x04000000 apaga o arquivo ao fechar.

### Apagar e mover
- **R16** Apagar arquivo aberto só funciona se todos permitirem (partilha 4); o nome some na hora.
- **R17** Apagar pasta como arquivo: 5. Remover arquivo como pasta: 267. Pasta com conteúdo: 145.
- **R18** Mover sobre existente: 183. Com a opção de substituir, funciona sobre arquivo, **inclusive quando a origem é pasta**, e falha com 5 sobre pasta. Pasta para dentro dela mesma: 87. Trocar só a caixa do nome funciona.

### Busca
- **R19** `?` vale um caractere que não seja ponto, ou nada diante de um ponto ou do fim. O ponto antes de `*` ou `?` vale um ponto ou o fim do nome. `*.*` pega tudo; `*.` no fim pega nomes sem ponto.
- **R20** `.` e `..` vêm primeiro e obedecem ao padrão. Os outros vêm na ordem do nome em maiúsculas (`_` depois de `Z`).
- **R21** Nada achado: 2. Fim: 18. Padrão terminado em barra: 87. Pasta que é arquivo: 267.

## Escolhas nossas, provisórias
- Só existe a unidade `C:`, que é a raiz do Linux. O programa vê todos os arquivos que quem o executa pode ver.
- `\\?\` ainda passa pela normalização; no Windows, não passa.
- Caminhos de rede dão sempre erro 53.
- A partilha só é controlada dentro do processo.
- Dos atributos, só existem pasta, comum e só leitura, este último em arquivos. Pedir só leitura em pasta dá sucesso sem efeito.
- Nomes que não são UTF-8 válido não aparecem na busca.

## Critérios de aceite
- [x] `arquivos.c` (casos-limite) com saída idêntica à do Windows.
- [x] `arquivos_c.c` (`fopen`, `fseek`, `rename`, `_findfirst`, entrada padrão) com saída idêntica.
- [ ] Trava de trechos, datas, espaço em disco e versões `A` das funções.
- [ ] Partilha entre processos.
- [ ] Unidades e raiz configuráveis.
- [ ] Fontes conferidas e spec revisada por uma pessoa.
