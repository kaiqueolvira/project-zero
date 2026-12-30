# Leitor de PDF: o que faz

Situações: **feito e testado** (teste automático ou visto no palco, sempre com documentos inventados) · **feito, não testado de verdade** · **não dá** ou **não feito**.

O Windows desenha as páginas (`Windows.Data.Pdf` para PDF, o motor de XPS para XPS e OXPS). Ele só desenha: não entrega
texto. Por isso busca, cópia, sumário e links vêm de um leitor próprio do arquivo. Sem rede, sem telemetria, sem IA.

## Abrir

| Função | Situação | Observação |
|---|---|---|
| Abrir PDF, XPS e OXPS | feito e testado | O tipo é visto pelo conteúdo, não pelo nome. Arquivo cortado ou estragado dá um aviso, não derruba |
| Documento com senha | feito e testado | RC4 de 40 e 128 bits, AES de 128 e 256. A senha fica só na memória. Para AES-256 o Windows não desenha: abrimos uma cópia decifrada, só na memória e só com a senha certa |
| Recentes e continuar de onde parou | feito e testado | Dá para desligar e limpar. Fica só neste PC |
| Soltar um arquivo na janela | feito, não testado de verdade | |

## Ver

| Função | Situação | Observação |
|---|---|---|
| Miniaturas e sumário (F4) | feito e testado | O sumário só aparece se o documento tiver um |
| Zoom, tamanho real, ajustar à largura e à página | feito e testado | Ctrl com a roda segura o ponto do mouse |
| Girar a visualização | feito e testado | Só na tela; o arquivo não muda |
| Duas páginas e capa separada | feito, com teste das contas | |
| Tela cheia (F11) | feito e testado | |
| Propriedades (Alt+Enter) | feito e testado | |

## Texto e links

| Função | Situação | Observação |
|---|---|---|
| Busca, com maiúsculas e palavra inteira | feito e testado | Acha com ou sem acento, em PDF e XPS |
| Selecionar e copiar texto | feito e testado até a área de transferência | A cópia para a área de transferência real não foi testada, para não mexer na sua |
| Página escaneada (só imagem) | não dá | Não há texto no arquivo. Reconhecer letras em imagem não foi feito |
| Fonte que não diz qual letra é qual | não dá em parte | Essas letras ficam fora da busca e da cópia; nada é adivinhado |
| Link para outra página | feito e testado | |
| Link da internet | feito e testado até a confirmação | Mostra o endereço inteiro e pergunta. Abrir o navegador não foi testado de verdade |

## Imprimir e salvar

| Função | Situação | Observação |
|---|---|---|
| Imprimir, com intervalo e ajuste à folha | feito, não testado de verdade | A página foi desenhada num papel de memória nos testes; nenhuma impressora foi usada |
| Salvar uma cópia | feito, não testado na tela | Copia o arquivo como ele está |
| Documento que proíbe copiar ou imprimir | feito e testado | Respeitado, com explicação |

## Fica de fora

| Função | Motivo |
|---|---|
| Preencher formulário, anotar, riscar, assinar | Não feito: o app só lê |
| Scripts, anexos, abrir programa, abrir outro arquivo | De propósito: arquivo de fora não executa nada |
