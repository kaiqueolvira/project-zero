## Autoavaliação
Último teste, em 24/12/2026: 685 de 685 comandos acionados e 37 de 37 partes. A rodada inteira, em 3001,8 s com a máquina muito ocupada, passou em 36 partes; `bi-fontes-rede` estourou o tempo de espera e passou sozinha logo depois, em 54,8 s.

**Nota: 6/10** pela régua da paridade. Dados, linguagem M, DAX e modelo estão perto do original. Os gráficos, a tabela, a matriz, os textos e os botões ganharam a maior parte das opções. Filtros avançados, navegação, relatórios paginados, painéis e alertas ainda não.

Pior que o original:
- DAX sem as funções `INFO` e sem calendários próprios no modelo. As funções de semana usam sempre semana de domingo a sábado.
- "Parar de esperar" uma consulta DAX libera a tela, mas o cálculo termina no servidor.
- A segurança por linha vale para conferir o relatório em "Exibir como". Quem abre o arquivo nesta máquina vê tudo.
- No modelo como código (TMDL), propriedades sem equivalente aqui são aceitas com aviso e ignoradas.
- SQL Server, Oracle, MySQL, PostgreSQL e os outros bancos montam a conexão pelo driver do fabricante, mas nunca foram testados com um servidor de verdade. Não há DirectQuery: os dados sempre são importados.
- Só parte das etapas vai para o banco: escolher, renomear, filtrar, ordenar, agrupar, contar e primeiras linhas. Comparação de texto é conferida aqui. O resto roda neste computador.
- Na linguagem M faltam Snappy, LZ4, Brotli e Zstandard na leitura de binários, Delta Lake, cubos e HDFS.
- Os mapas usam pontos e contornos locais. Não há mapa de ruas, e os contornos prontos de estados e países ainda não vêm no programa: a pessoa importa o arquivo.
- O visual em R monta e pede autorização, mas nunca foi testado, porque o R não está instalado aqui. O visual em Python foi testado.
- Perguntas e anomalias usam regras próprias e a IA local; entendem menos formas de perguntar que o original.
- Sem página de detalhamento, dica por página, agrupamento de visuais e layout de celular.
- Sem relatórios paginados, painéis, alertas, métricas e analisador de desempenho.
- Os cálculos leem as tabelas inteiras na memória. O teste usa 240 linhas; o desempenho com muitos dados não foi medido.
- Arquivo escolhido pela tela não se atualiza sozinho; é preciso importar de novo.
- A narrativa depende do modelo local. Com o modelo pequeno dos testes, o texto sai fraco.

Diferença proposital: o relatório é gravado a cada mudança, e o arquivo próprio é o `.sobi`, com os dados dentro.

Bugs conhecidos:
- Os visuais piscam por um instante depois de cada mudança, porque a página é redesenhada inteira.
- Rótulos da rosca saem cortados em visual estreito.
- Em botão pequeno, o "…" do visual selecionado cobre o fim do texto.
- No triângulo retângulo, o texto não fica bem no meio da forma.
- No modo de leitura, a escolha feita na segmentação fica gravada no relatório.
- Com Shift, as setas movem o visual menos (1 px); no original movem mais.
