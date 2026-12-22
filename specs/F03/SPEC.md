# F03 · Recursos de executáveis (leitura)

| Campo | Valor |
|---|---|
| Estado | em revisão; implementação em `crates/formatos/src/recursos.rs` |
| Analista | sessão assistida por IA, 22/12/2026 |
| Revisor | pendente |
| Exceção da seção 4 usada? | não |
| Depende de | F02 |

## Objetivo
Listar os recursos de um executável e interpretar textos e informação de versão.

## Fora do escopo desta etapa
Montar ícones, diálogos, menus e aceleradores (próxima etapa da F03), gravar recursos e escolher idioma ou arquivo de tradução. A escolha é da API, não do formato.

## Fontes
- "PE Format", "Resource File Formats" e "VERSIONINFO", Microsoft Learn. Escrita de conhecimento prévio; **falta conferir com as páginas na revisão**. O layout foi validado por E1.

## Comportamento
- **R1** O diretório 2 do executável aponta uma árvore de três níveis: tipo, nome e idioma. As posições dentro dela contam a partir do início do diretório.
- **R2** Cada galho tem 12 bytes ignorados, quantidade de entradas com texto (2) e com número (2), e entradas de 8 bytes: identificador e destino.
- **R3** Bit mais alto do identificador ligado: posição de um texto, com tamanho em 2 bytes e UTF-16. Desligado: número de 16 bits. O idioma é sempre número.
- **R4** Bit mais alto do destino ligado: outro galho. Desligado: folha, com endereço na imagem (4) e tamanho (4). Árvore com mais ou menos de três níveis é erro.
- **R5** Tipo 6 guarda 16 textos por bloco, cada um com tamanho em 2 bytes e UTF-16. O texto `i` do bloco `b` tem o número `(b − 1) × 16 + i`.
- **R6** Tipo 16 guarda blocos aninhados: tamanho total (2), tamanho do valor (2), tipo (2; 1 = texto), chave UTF-16 com terminador, valor e filhos. Valor e filhos são alinhados a 4 bytes. Em valor de texto, o tamanho conta caracteres.
- **R7** O valor do bloco de fora traz, em 8 e 16, as versões do arquivo e do produto. Os rótulos ficam em `StringFileInfo` → idioma e página → nome.
- **R8** Há um teto de trabalho por arquivo, contra árvores que reaproveitam galhos.

## Experimentos
- **E1** `recursos_windows.py`: três amostras do sistema, 3.989 arquivos, comparadas com a API de recursos. 45.097 recursos com o mesmo conteúdo, 3.983 versões, 32.076 rótulos e 19.309 textos. **0 divergentes.**
- **E2** Ao abrir um arquivo, o Windows pode devolver recursos de um par `.mui` (tradução) ou `.mun` (`SystemResources`). A prova evita isso com uma cópia temporária.
- **E3** Nome de recurso iniciado por `#` não é alcançável pela API, que o lê como número. O leitor lista esses recursos mesmo assim.

## Dúvidas abertas
- Regra exata de desvio para `.mui` e `.mun`: assunto das partes A03 e A06.

## Critérios de aceite
- [x] Mesmos bytes que a API de recursos nas amostras.
- [x] Teste para os requisitos R1 a R7.
- [ ] Ícones, diálogos e menus.
- [ ] Fuzzing de 1 hora sem pânico.

## Revisão
- [x] Sem código ou pseudocódigo de terceiros
- [x] Sem nomes internos não documentados
- [ ] Toda afirmação tem fonte conferida
- [ ] Revisão feita por uma pessoa
