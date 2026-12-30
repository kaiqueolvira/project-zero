//! Power BI Desktop: importar, transformar, modelar, calcular e montar relatórios.
use crate::{cmds, desenho, entrada, loja::Loja, novo_id, saida, txt};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use so_core::{s, App, Ctx};
use std::path::Path;

pub mod consulta;
mod objetos; mod visual; mod tmdl;
pub mod dax; mod dax_fin;
pub mod editor;
pub mod exemplos; pub mod fontes;
mod formas; mod grade; mod cartao; mod imagens; mod gantt; mod arvore; mod influencia; mod geo; mod mapa; mod texto; pub mod script;
pub mod gera;
pub mod grafico; pub mod eixos; pub mod quadro; pub mod analise;
mod condicao; mod filtro; mod navega; mod tema; mod painel; mod alertas; mod metas; mod celular;
#[allow(dead_code)]
pub mod m;
pub mod modelo;
pub mod passos;
pub mod tabela;
use consulta::{lista, Pedido};
use modelo::{igual, Modelo};
use tabela::{self as tb, Tab, V};

pub const VISUAIS: &[&str] = &["barras", "barras_empilhadas", "barras_100", "colunas", "colunas_empilhadas", "colunas_100", "linha", "area", "area_empilhada", "area_100", "combo", "combo_empilhado", "faixas", "cascata", "funil", "dispersao", "pizza", "rosca", "treemap", "indicador", "cartao", "cartao_classico", "cartao_linhas", "gantt", "arvore", "influenciadores", "mapa", "mapa_formas", "kpi", "tabela", "matriz", "segmentacao", "texto", "forma", "imagem", "botao", "narrativa", "fluxo", "script", "metas", "perguntas", "nav_paginas", "nav_marcadores"];

pub fn app() -> App {
    const R: &str = "Nome do relatório";
    App { id: "bi", name: "BI", desc: "Importar, modelar e analisar dados em relatórios", color: "#8a6100", icon: "data_bar_vertical", assets: crate::assets, cmds: cmds![
        ("listar_relatorios", "Lista os relatórios salvos", {}, [], false, listar),
        ("criar_relatorio", "Cria um relatório vazio com uma página", {"nome":{"type":"string","description":R}}, ["nome"], true, criar),
        ("abrir_relatorio", "Devolve o relatório inteiro (consultas, relações, medidas, páginas, visuais) e o resumo do modelo com tabelas, colunas, tipos e erros", {"nome":{"type":"string"}}, ["nome"], false, abrir),
        ("renomear_relatorio", "Renomeia o relatório", {"nome":{"type":"string"},"novo":{"type":"string"}}, ["nome","novo"], true, renomear),
        ("duplicar_relatorio", "Copia o relatório com outro nome", {"nome":{"type":"string"},"novo":{"type":"string"}}, ["nome","novo"], true, duplicar),
        ("excluir_relatorio", "Move o relatório para a lixeira do app", {"nome":{"type":"string"}}, ["nome"], true, excluir),
        ("exportar_relatorio", "Exporta o relatório com os dados num arquivo .sobi", {"nome":{"type":"string"},"caminho":{"type":"string","description":"Caminho absoluto de saída"},"sobrescrever":{"type":"boolean"}}, ["nome"], false, exportar_relatorio),
        ("importar_relatorio", "Abre um arquivo .sobi exportado", {"caminho":{"type":"string"},"conteudo_base64":{"type":"string"},"arquivo":{"type":"string"},"nome":{"type":"string"}}, [], true, importar_relatorio),
        ("desfazer", "Desfaz a última mudança no relatório", {"nome":{"type":"string"}}, ["nome"], true, desfazer),
        ("refazer", "Refaz a mudança desfeita", {"nome":{"type":"string"}}, ["nome"], true, refazer),
        ("previa_arquivo", "Mostra as primeiras linhas de um CSV, XLSX ou JSON antes de importar, e as abas da planilha", {"caminho":{"type":"string"},"conteudo_base64":{"type":"string"},"arquivo":{"type":"string","description":"Nome do arquivo, com extensão"},"aba":{"type":"string"},"separador":{"type":"string"}}, [], false, previa),
        ("importar", "Importa CSV, XLSX ou JSON como nova consulta. Promove cabeçalhos, detecta tipos e relações", {"relatorio":{"type":"string"},"caminho":{"type":"string"},"conteudo_base64":{"type":"string"},"arquivo":{"type":"string"},"nome":{"type":"string","description":"Nome da tabela; padrão é o do arquivo ou da aba"},"abas":{"type":"array","items":{"type":"string"},"description":"Abas do XLSX; padrão é a primeira"},"separador":{"type":"string"},"cabecalho":{"type":"boolean"}}, ["relatorio"], true, importar),
        ("inserir_dados", "Cria uma tabela a partir de linhas digitadas", {"relatorio":{"type":"string"},"nome":{"type":"string"},"colunas":{"type":"array","items":{"type":"string"}},"linhas":{"type":"array","items":{"type":"array"}}}, ["relatorio","nome","colunas","linhas"], true, inserir),
        ("conectar_dados", "Liga uma tabela do app Dados (SQLite local) como consulta; atualiza sozinha", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"nome":{"type":"string"}}, ["relatorio","tabela"], true, conectar),
        ("atualizar", "Relê do disco os arquivos importados por caminho", {"relatorio":{"type":"string"}}, ["relatorio"], true, atualizar),
        ("ver_consulta", "Mostra o resultado da consulta até certa etapa, com linhas e perfil das colunas (qualidade, distribuição, estatísticas)", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"amostra":{"type":"integer","description":"Linhas usadas no perfil; padrão todas"},"ate":{"type":"integer","description":"Quantas etapas aplicar; padrão todas"},"de":{"type":"integer"},"n":{"type":"integer"},"perfil":{"type":"boolean"}}, ["relatorio","consulta"], false, ver_consulta),
        ("salvar_etapas", tabela::ETAPAS, {"relatorio":{"type":"string"},"consulta":{"type":"string"},"etapas":{"type":"array","items":{"type":"object","properties":{"tipo":{"type":"string"}},"required":["tipo"]},"description":"Lista completa de etapas, na ordem; cada uma com 'tipo' e os campos indicados na descrição"}}, ["relatorio","consulta","etapas"], true, salvar_etapas),
        ("consulta_salvar", "Renomeia, duplica, referencia uma consulta ou liga/desliga o carregamento no modelo", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"acao":{"type":"string","enum":["renomear","duplicar","referenciar","carregar","nao_carregar","atualizar","nao_atualizar","grupo","descricao","mover"]},"posicao":{"type":"integer"},"novo":{"type":"string"}}, ["relatorio","consulta","acao"], true, consulta_salvar),
        ("codigo_m", "Código em linguagem M da consulta, como no editor avançado. Com 'conferir', só diz se um código está bem escrito", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"ate":{"type":"integer"},"conferir":{"type":"string"}}, ["relatorio"], false, editor::codigo_m),
        ("salvar_codigo_m", "Troca a consulta inteira pelo código M dado (let … in …). Etapa igual à de antes continua editável pela tela", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"codigo":{"type":"string"}}, ["relatorio","consulta","codigo"], true, editor::salvar_codigo_m),
        ("consulta_nova_m", "Cria uma consulta a partir de código M; sem código, uma consulta em branco", {"relatorio":{"type":"string"},"nome":{"type":"string"},"codigo":{"type":"string"},"grupo":{"type":"string"},"carregar":{"type":"boolean"}}, ["relatorio"], true, editor::consulta_nova),
        ("formula_etapa", "Barra de fórmulas: troca a expressão M de uma etapa (0 é a fonte)", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"etapa":{"type":"integer"},"codigo":{"type":"string"}}, ["relatorio","consulta","etapa","codigo"], true, editor::formula_etapa),
        ("etapa_renomear", "Muda o nome ou a descrição de uma etapa (0 é a fonte)", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"etapa":{"type":"integer"},"novo":{"type":"string"},"descricao":{"type":"string"}}, ["relatorio","consulta","etapa"], true, editor::etapa_renomear),
        ("etapa_extrair", "Leva as etapas anteriores para uma consulta nova, de que esta passa a partir", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"etapa":{"type":"integer"},"novo":{"type":"string"}}, ["relatorio","consulta","etapa","novo"], true, editor::extrair_anteriores),
        ("parametro_salvar", "Cria ou altera (com 'atual') um parâmetro de consulta, usado pelo nome no código M e nos filtros", {"relatorio":{"type":"string"},"nome":{"type":"string"},"atual":{"type":"string"},"tipo_dado":{"type":"string"},"valor":{},"lista":{"type":"array"},"consulta_lista":{"type":"string"},"obrigatorio":{"type":"boolean"},"descricao":{"type":"string"}}, ["relatorio","nome"], true, editor::parametro_salvar),
        ("parametro_converter", "Consulta de um valor vira parâmetro; parâmetro vira consulta", {"relatorio":{"type":"string"},"consulta":{"type":"string"}}, ["relatorio","consulta"], true, editor::converter_parametro),
        ("funcao_criar", "Cria uma função a partir da consulta: os parâmetros que ela usa viram argumentos", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"nome":{"type":"string"}}, ["relatorio","consulta","nome"], true, editor::criar_funcao),
        ("funcao_invocar", "Chama uma função do relatório e guarda o resultado numa consulta nova", {"relatorio":{"type":"string"},"funcao":{"type":"string"},"argumentos":{"type":"array"},"nome":{"type":"string"}}, ["relatorio","funcao"], true, editor::invocar_funcao),
        ("fonte_navegar", "Abre uma fonte em código M sem gravar: lista os itens do Navegador ou a prévia da tabela (item escolhe um)", {"relatorio":{"type":"string"},"codigo":{"type":"string"},"item":{"type":"integer"},"n":{"type":"integer"}}, ["relatorio","codigo"], false, fontes::navegar),
        ("drivers_odbc", "Drivers de banco (ODBC de 64 bits) instalados no Windows", {}, [], false, fontes::drivers),
        ("fontes_caminhos", "Lista arquivos, pastas, endereços e servidores citados nas consultas; com de e para, troca em todas", {"relatorio":{"type":"string"},"de":{"type":"string"},"para":{"type":"string"}}, ["relatorio"], true, fontes::caminhos),
        ("credencial_m", "Guarda ou retira (tirar) usuário e senha de um banco ou endereço, cifrados com a conta do Windows. Use só com o que a pessoa informou", {"fonte":{"type":"string"},"usuario":{"type":"string"},"senha":{"type":"string"},"tirar":{"type":"boolean"}}, ["fonte"], true, editor::credencial),
        ("acesso_m", "Lista, libera ou retira o que o código M pode usar: arquivo, pasta, web:endereço, envia:endereço, banco:... ou sql:... (copie o caminho que veio no erro). Libere só o que a pessoa pediu", {"caminho":{"type":"string"},"tirar":{"type":"boolean"}}, [], true, editor::permitir_acesso),
        ("funcoes_m", "Lista as funções da linguagem M, com busca", {"busca":{"type":"string"}}, [], false, editor::funcoes_m),
        ("operacoes_coluna", "Lista as operações da etapa 'aplicar': texto, número, data, hora, duração e entre colunas", {}, [], false, editor::operacoes_coluna),
        ("consulta_dependencias", "Fontes, consultas e quem depende de quem", {"relatorio":{"type":"string"}}, ["relatorio"], false, editor::dependencias),
        ("consulta_diagnostico", "Mede o tempo de cada etapa da consulta", {"relatorio":{"type":"string"},"consulta":{"type":"string"}}, ["relatorio","consulta"], false, editor::diagnostico),
        ("consulta_valores", "Valores distintos de uma coluna da consulta, com contagem, para montar filtro", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"coluna":{"type":"string"},"ate":{"type":"integer"},"busca":{"type":"string"},"n":{"type":"integer"}}, ["relatorio","consulta","coluna"], false, editor::valores),
        ("consulta_celula", "Campos de uma coluna aninhada (tabela, lista ou registro) ou, com 'linha', o conteúdo da célula", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"coluna":{"type":"string"},"linha":{"type":"integer"},"ate":{"type":"integer"}}, ["relatorio","consulta","coluna"], false, editor::celula),
        ("consulta_estimar", "Conta quantas linhas têm par antes de mesclar", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"outra":{"type":"string"},"chaves_esq":{"type":"array"},"chaves_dir":{"type":"array"},"ate":{"type":"integer"}}, ["relatorio","consulta","outra","chaves_esq","chaves_dir"], false, editor::estimar),
        ("coluna_exemplos", "Deduz a fórmula de uma coluna nova a partir de resultados digitados", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"exemplos":{"type":"array","items":{"type":"object"},"description":"[{linha (a partir de 0), valor}]"},"colunas":{"type":"array","items":{"type":"string"}},"ate":{"type":"integer"}}, ["relatorio","consulta","exemplos"], false, editor::exemplos),
        ("consulta_plano", "Onde cada etapa da consulta roda", {"relatorio":{"type":"string"},"consulta":{"type":"string"}}, ["relatorio","consulta"], false, editor::plano),
        ("privacidade_m", "Mostra ou muda os níveis de privacidade das fontes: nenhum, particular, organizacional ou publico", {"relatorio":{"type":"string"},"ignorar":{"type":"boolean"},"niveis":{"type":"object"}}, ["relatorio"], true, editor::privacidade),
        ("consulta_copiar", "Texto com a consulta e as de que ela depende, para colar em outro relatório", {"relatorio":{"type":"string"},"consulta":{"type":"string"}}, ["relatorio","consulta"], false, editor::copiar_consulta),
        ("consulta_colar", "Cola consultas copiadas, ou cria uma a partir de código M", {"relatorio":{"type":"string"},"texto":{"type":"string"}}, ["relatorio","texto"], true, editor::colar_consulta),
        ("excluir_do_modelo", "Exclui consulta, tabela calculada, coluna calculada ou medida", {"relatorio":{"type":"string"},"tipo":{"type":"string","enum":["consulta","tabela","coluna","medida"]},"tabela":{"type":"string"},"nome":{"type":"string"}}, ["relatorio","tipo","nome"], true, excluir_modelo),
        ("dados_tabela", "Linhas de uma tabela do modelo, com ordenação e busca", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"de":{"type":"integer"},"n":{"type":"integer"},"ordenar":{"type":"string"},"desc":{"type":"boolean"},"busca":{"type":"string"}}, ["relatorio","tabela"], false, dados_tabela),
        ("medida_salvar", "Cria ou altera uma medida DAX. A fórmula é conferida e avaliada antes de gravar", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"nome":{"type":"string"},"formula":{"type":"string","description":"Ex.: CALCULATE(SUM(Vendas[Valor]), Produtos[Categoria] = \"A\")"},"formato":{"type":"string","description":"Máscara: #,##0.00 · 0.0% · R$ #,##0.00"},"nome_antigo":{"type":"string"},"oculta":{"type":"boolean"}}, ["relatorio","tabela","nome","formula"], true, medida_salvar),
        ("coluna_calculada_salvar", "Cria ou altera uma coluna calculada em DAX", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"nome":{"type":"string"},"formula":{"type":"string"},"nome_antigo":{"type":"string"}}, ["relatorio","tabela","nome","formula"], true, coluna_salvar),
        ("tabela_calculada_salvar", "Cria ou altera uma tabela calculada em DAX (ex.: CALENDARAUTO())", {"relatorio":{"type":"string"},"nome":{"type":"string"},"formula":{"type":"string"},"nome_antigo":{"type":"string"}}, ["relatorio","nome","formula"], true, tabela_salvar),
        ("campo_config", "Propriedades de uma coluna: formato, ocultar, classificar por outra coluna, agregação padrão. Sem 'coluna', oculta/mostra a tabela", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"coluna":{"type":"string"},"formato":{"type":"string"},"oculta":{"type":"boolean"},"ordenar_por":{"type":"string"},"agregacao":{"type":"string","enum":["soma","media","minimo","maximo","contagem","distintos","mediana","desvio","variancia","nenhuma"]},"x":{"type":"number"},"y":{"type":"number"}}, ["relatorio","tabela"], true, campo_config),
        ("relacao_salvar", "Cria ou altera um relacionamento. 'de' é o lado muitos, 'para' o lado um", {"relatorio":{"type":"string"},"id":{"type":"string"},"de":{"type":"object","properties":{"tabela":{"type":"string"},"coluna":{"type":"string"}}},"para":{"type":"object","properties":{"tabela":{"type":"string"},"coluna":{"type":"string"}}},"cardinalidade":{"type":"string","enum":["*:1","1:1","*:*"]},"direcao":{"type":"string","enum":["unica","ambas"]},"ativa":{"type":"boolean"}}, ["relatorio","de","para"], true, relacao_salvar),
        ("relacao_excluir", "Exclui um relacionamento", {"relatorio":{"type":"string"},"id":{"type":"string"}}, ["relatorio","id"], true, relacao_excluir),
        ("detectar_relacoes", "Procura e cria relacionamentos por nome e unicidade das colunas", {"relatorio":{"type":"string"}}, ["relatorio"], true, detectar_relacoes),
        ("avaliar_dax", "Executa uma consulta DAX: EVALUATE <tabela> ou uma expressão", {"relatorio":{"type":"string"},"consulta":{"type":"string"}}, ["relatorio","consulta"], false, avaliar_dax),
        ("funcao_salvar", "Cria, altera ou exclui uma função DAX do usuário. Fórmula: (a : SCALAR INT64, t : TABLEREF, m : MEASUREREF) => expressão", {"relatorio":{"type":"string"},"nome":{"type":"string"},"formula":{"type":"string"},"descricao":{"type":"string"},"nome_antigo":{"type":"string"},"excluir":{"type":"boolean"}}, ["relatorio","nome"], true, objetos::funcao_salvar),
        ("grupo_calculo_salvar", "Cria, altera ou exclui um grupo de cálculo. Itens usam SELECTEDMEASURE(); 'formato' do item é uma expressão DAX que devolve a máscara", {"relatorio":{"type":"string"},"nome":{"type":"string"},"nome_antigo":{"type":"string"},"coluna":{"type":"string"},"precedencia":{"type":"integer"},"descricao":{"type":"string"},"itens":{"type":"array","items":{"type":"object"},"description":"[{nome, formula, formato}] na ordem de exibição"},"sem_selecao":{"type":"object"},"varias_selecoes":{"type":"object"},"excluir":{"type":"boolean"}}, ["relatorio","nome"], true, objetos::grupo_salvar),
        ("papel_salvar", "Cria, altera ou exclui um papel de segurança: 'tabelas' = {Tabela: expressão DAX verdadeira nas linhas visíveis}; 'objetos' = {\"Tabela\" ou \"Tabela[Coluna]\": \"nenhum\"}", {"relatorio":{"type":"string"},"nome":{"type":"string"},"nome_antigo":{"type":"string"},"tabelas":{"type":"object"},"objetos":{"type":"object"},"excluir":{"type":"boolean"}}, ["relatorio","nome"], true, objetos::papel_salvar),
        ("hierarquia_salvar", "Cria, altera ou exclui uma hierarquia de colunas de uma tabela", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"nome":{"type":"string"},"nome_antigo":{"type":"string"},"niveis":{"type":"array","items":{"type":"string"}},"excluir":{"type":"boolean"}}, ["relatorio","tabela","nome"], true, objetos::hierarquia_salvar),
        ("parametro_criar", "Cria um parâmetro numérico (minimo, maximo, incremento, padrao) ou de campos (campos: [{nome, medida} ou {nome, tabela, coluna}]) e, com 'pagina', uma segmentação para escolher", {"relatorio":{"type":"string"},"nome":{"type":"string"},"tipo":{"type":"string","enum":["numero","campos"]},"minimo":{"type":"number"},"maximo":{"type":"number"},"incremento":{"type":"number"},"padrao":{"type":"number"},"campos":{"type":"array","items":{"type":"object"}},"pagina":{"type":"string"}}, ["relatorio","nome","tipo"], true, objetos::parametro_criar),
        ("grupo_valores_salvar", "Cria ou altera um campo de grupos (grupos: [{nome, valores}], outros) ou de faixas (tamanho, ou quantidade de faixas) a partir de uma coluna", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"coluna":{"type":"string"},"nome":{"type":"string"},"nome_antigo":{"type":"string"},"grupos":{"type":"array","items":{"type":"object"}},"outros":{"type":"string"},"tamanho":{"type":"number"},"unidade":{"type":"string","enum":["dia","mes","ano"]},"quantidade":{"type":"integer"}}, ["relatorio","tabela","coluna","nome"], true, objetos::grupo_valores),
        ("dax_aplicar", "Grava no modelo as medidas e funções declaradas em DEFINE de uma consulta DAX; `///` acima vira a descrição", {"relatorio":{"type":"string"},"consulta":{"type":"string"},"nomes":{"type":"array","items":{"type":"string"},"description":"Só estas; vazio grava todas"}}, ["relatorio","consulta"], true, objetos::aplicar_dax),
        ("dax_definicoes", "Lista o que uma consulta DAX declara em DEFINE e se já existe no modelo", {"relatorio":{"type":"string"},"consulta":{"type":"string"}}, ["relatorio","consulta"], false, objetos::definicoes_dax),
        ("dax_formatar", "Indenta uma fórmula ou consulta DAX e põe funções em maiúsculas", {"texto":{"type":"string"}}, ["texto"], false, objetos::formatar_dax),
        ("consulta_dax_rapida", "Gera uma consulta DAX pronta: linhas (100 primeiras), estatisticas, previa, medidas, medidas_tabela, avaliar, referencias, nova_medida", {"relatorio":{"type":"string"},"tipo":{"type":"string"},"tabela":{"type":"string"},"coluna":{"type":"string"},"medida":{"type":"string"}}, ["relatorio","tipo"], false, objetos::rapida),
        ("consultas_dax_salvar", "Guarda as guias de consulta DAX no relatório: [{nome, texto}]", {"relatorio":{"type":"string"},"guias":{"type":"array","items":{"type":"object"}}}, ["relatorio","guias"], true, objetos::guias_dax),
        ("modelo_config", "Opções do modelo: medidas_implicitas (false obriga a usar medidas no lugar da soma automática)", {"relatorio":{"type":"string"},"medidas_implicitas":{"type":"boolean"}}, ["relatorio"], true, objetos::modelo_config),
        ("tmdl_gerar", "Modelo como código TMDL: tudo, ou só 'objetos' (tabela:Nome, medida:Nome, funcao:Nome, papel:Nome, relacoes)", {"relatorio":{"type":"string"},"objetos":{"type":"array","items":{"type":"string"}}}, ["relatorio"], false, tmdl::gerar),
        ("tmdl_conferir", "Confere um código TMDL sem gravar: problemas com linha e diferenças antes e depois", {"relatorio":{"type":"string"},"texto":{"type":"string"}}, ["relatorio","texto"], false, tmdl::conferir),
        ("tmdl_aplicar", "Aplica um código TMDL ao modelo. 'table' substitui medidas e colunas calculadas da tabela; 'ref table' só acrescenta ou troca o que está dentro", {"relatorio":{"type":"string"},"texto":{"type":"string"}}, ["relatorio","texto"], true, tmdl::aplicar),
        ("funcoes_dax", "Lista as funções DAX disponíveis por categoria", {}, [], false, funcoes),
        ("pagina_salvar", "Cria (sem id) ou altera uma página: nome, largura, altura, fundo, oculta", {"relatorio":{"type":"string"},"pagina":{"type":"object","properties":{"id":{"type":"string"},"nome":{"type":"string"},"largura":{"type":"number"},"altura":{"type":"number"},"fundo":{"type":"string"},"oculta":{"type":"boolean"},"interacoes":{"type":"object"}}},"posicao":{"type":"integer"}}, ["relatorio","pagina"], true, pagina_salvar),
        ("pagina_duplicar", "Duplica a página com seus visuais", {"relatorio":{"type":"string"},"id":{"type":"string"}}, ["relatorio","id"], true, pagina_duplicar),
        ("pagina_excluir", "Exclui a página", {"relatorio":{"type":"string"},"id":{"type":"string"}}, ["relatorio","id"], true, pagina_excluir),
        ("visual_salvar", "Cria (sem id) ou altera visuais numa página. Tipos: barras, barras_empilhadas, barras_100, colunas, colunas_empilhadas, colunas_100, linha, area, area_empilhada, area_100, combo, combo_empilhado, faixas, cascata, funil, dispersao, pizza, rosca, treemap, indicador, cartao, cartao_classico, cartao_linhas, gantt, arvore, influenciadores, mapa, mapa_formas, kpi, tabela, matriz, segmentacao, texto, forma, imagem, botao. Campos por tipo em 'campos': eixo, legenda, valores, linhas2 (combo, combo_empilhado), dicas (campos extras da dica), linhas e colunas (matriz), meta/minimo/maximo (indicador, kpi), tarefas (até 4 níveis)/inicio/fim/progresso (gantt), explicar (arvore, influenciadores), analisar e expandir (influenciadores), latitude/longitude/caminho/ordem_ponto (mapa; o local vai em eixo e aceita países, estados e cidades grandes). A árvore guarda o caminho em 'arvore': [{campo:{tabela,coluna}|modo:maior|menor, valor, preso}]", {"relatorio":{"type":"string"},"pagina":{"type":"string","description":"id da página"},"visuais":{"type":"array","items":{"type":"object","properties":{"id":{"type":"string"},"tipo":{"type":"string"},"titulo":{"type":"string"},"x":{"type":"number"},"y":{"type":"number"},"w":{"type":"number"},"h":{"type":"number"},"campos":{"type":"object","description":"Cada campo é {tabela,coluna,op?} ou {medida}"},"filtros":{"type":"array"},"ordem":{"type":"object"},"formato":{"type":"object","description":"titulo, legenda (topo|direita|baixo|nao), rotulos, eixo_x, eixo_y, grade, cor, cores, titulo_x, titulo_y, y_min, y_max, y_log, y_inverter, y2_min, y2_max, eixos_iguais, val_unidade e rot_unidade (nenhuma|mil|milhao|bilhao|trilhao), val_casas, rot_casas, rot_pos (dentro|centro|base|abaixo), rotulos_total, rotulos_serie, espaco, espaco_series, linha_largura, linha_estilo (tracejada|pontilhada|propria), linha_tracos, interpolacao (suave|cardinal|degrau), marcador_forma (quadrado|losango|triangulo|cruz|xis), marcador_tamanho, series ({nome: opções só daquela série}), grade_cor, grade_estilo, grade_largura, cat_concatenar, linhas_constantes, linha_media, tendencia; no quadro: subtitulo, fundo, fundo_transp, borda, borda_cor, borda_raio, borda_largura, sombra, brilho, alt (texto alternativo). 'fx' liga qualquer opção a um campo ou medida: {fx:{fundo:{medida:'Cor'}, titulo_texto:{medida:'Título'}}}"}}}}}, ["relatorio","pagina","visuais"], true, visual_salvar),
        ("visual_excluir", "Exclui visuais da página", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"ids":{"type":"array","items":{"type":"string"}}}, ["relatorio","pagina","ids"], true, visual_excluir),
        ("filtros_salvar", "Define os filtros do relatório ou de uma página. Cada filtro: {tabela,coluna,op,valor}, {..,conds:[{op,valor}],juncao:e|ou} ou {..,topn:{n,por:{medida},fim}}. op: = <> > >= < <= contem nao_contem comeca nao_comeca termina nao_termina vazio nao_vazio vazia nao_vazia entre em nao_em ultimos_dias relativo (valor: {quando: ultimo|este|proximo, n, unidade: minutos|horas|dias|semanas|meses|trimestres|anos|semanas_cal|meses_cal|anos_cal, incluir_hoje}). Pontos: {campos:[…], valores:[[…]], excluir}. nome, bloqueado e oculto valem para quem lê", {"relatorio":{"type":"string"},"pagina":{"type":"string","description":"id da página; sem ele, vale para todas"},"filtros":{"type":"array","items":{"type":"object"}}}, ["relatorio","filtros"], true, filtros_salvar),
        ("tema_salvar", "Define o tema: um pronto pelo nome (pronto) ou {nome, base, cores, texto, sub, grade, fundo, fonte, sentimento:{bom,neutro,ruim}, divergente:{min,centro,max,nulo}, estrutura:{realce,link}, classes:{destaque,cabecalho,titulo,rotulo:{fonte,tamanho,cor}}, estilos:{\"*\" ou tipo:{formato}}, pagina:{largura,altura,fundo,papel}, filtros:{fundo,texto,cartao}}", {"relatorio":{"type":"string"},"tema":{"type":"object"},"pronto":{"type":"string"}}, ["relatorio"], true, tema::salvar),
        ("temas_listar", "Temas prontos (claros, escuros, acessíveis) e temas base", {}, [], false, tema::listar),
        ("tema_importar", "Importa tema do arquivo JSON (formato do Power BI). Com 'conferir', só mostra erros e o que não tem equivalente", {"relatorio":{"type":"string"},"caminho":{"type":"string"},"arquivo":{"type":"string"},"conteudo_base64":{"type":"string"},"conferir":{"type":"boolean"}}, ["relatorio"], true, tema::importar),
        ("tema_exportar", "Baixa o tema em JSON aceito pelo Power BI; 'completo' leva também as opções que só existem aqui", {"relatorio":{"type":"string"},"completo":{"type":"boolean"},"caminho":{"type":"string"},"sobrescrever":{"type":"boolean"}}, ["relatorio"], false, tema::exportar),
        ("predefinicao", "Predefinição de estilo por tipo de visual: criar (do formato do visual pagina+id), renomear, padrao, excluir", {"relatorio":{"type":"string"},"acao":{"type":"string","enum":["criar","renomear","padrao","excluir"]},"nome":{"type":"string"},"novo":{"type":"string"},"tipo":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"padrao":{"type":"boolean"}}, ["relatorio","acao","nome"], true, tema::predef),
        ("celular", "Layout de celular da página: automatico, por {itens:[{id,x,y,w,h}]}, tirar {ids}, limpar, formato {id,formato}, herdar {id,opcao}, camada {id,para}, fundo", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"acao":{"type":"string","enum":["automatico","por","tirar","limpar","formato","herdar","camada","fundo"]},"itens":{"type":"array","items":{"type":"object"}},"ids":{"type":"array","items":{"type":"string"}},"id":{"type":"string"},"formato":{"type":"object"},"opcao":{"type":"string"},"para":{"type":"string"},"fundo":{"type":"string"}}, ["relatorio","pagina","acao"], true, celular::acao),
        ("medir_visual", "Tempo de preparo, consulta e desenho de um visual, com a consulta DAX equivalente", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"selecao":{"type":"array","items":{"type":"object"}}}, ["relatorio","pagina","id"], false, celular::medir),
        ("paineis_listar", "Lista os painéis", {}, [], false, painel::listar),
        ("painel_abrir", "Blocos e opções de um painel", {"painel":{"type":"string"}}, ["painel"], false, painel::abrir),
        ("painel_acao", "criar, renomear, duplicar, excluir, opcoes {tema, fundo, imagem, perguntas, fluxo, celular}, desfazer e refazer", {"painel":{"type":"string"},"acao":{"type":"string","enum":["criar","renomear","duplicar","excluir","opcoes","desfazer","refazer"]},"novo":{"type":"string"},"opcoes":{"type":"object"}}, ["painel","acao"], true, painel::acao),
        ("bloco_salvar", "Cria (sem id) ou altera blocos: tipo visual, pagina, imagem {url}, texto ou web {conteudo}, intervalo {caminho, aba, intervalo}, tempo {conjunto, estilo, valores, eixo, legenda, janela, unidade}; mais titulo, subtitulo, link, tema, x, y, w, h em 12 colunas", {"painel":{"type":"string"},"bloco":{"type":"object"},"blocos":{"type":"array","items":{"type":"object"}}}, ["painel"], true, painel::bloco_salvar),
        ("bloco_excluir", "Exclui blocos do painel; o relatório não muda", {"painel":{"type":"string"},"ids":{"type":"array","items":{"type":"string"}}}, ["painel","ids"], true, painel::bloco_excluir),
        ("bloco_fixar", "Fixa no painel um visual salvo (pagina+id), um avulso (visual) ou a página inteira", {"painel":{"type":"string"},"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"visual":{"type":"object"},"selecao":{"type":"array","items":{"type":"object"}},"bloco":{"type":"object"}}, ["painel","relatorio","pagina"], true, painel::bloco_fixar),
        ("bloco_copiar", "Copia um bloco para outro painel", {"painel":{"type":"string"},"id":{"type":"string"},"para":{"type":"string"}}, ["painel","id","para"], true, painel::bloco_copiar),
        ("bloco_ver", "Desenho e dados de um bloco", {"painel":{"type":"string"},"id":{"type":"string"},"largura":{"type":"number"},"altura":{"type":"number"},"selecao":{"type":"array","items":{"type":"object"}}}, ["painel","id"], false, painel::bloco_ver),
        ("bloco_dados", "Exporta os dados do bloco em csv ou xlsx", {"painel":{"type":"string"},"id":{"type":"string"},"formato":{"type":"string"},"caminho":{"type":"string"},"sobrescrever":{"type":"boolean"}}, ["painel","id"], false, painel::bloco_dados),
        ("painel_perguntar", "Pergunta em português sobre os relatórios do painel", {"painel":{"type":"string"},"pergunta":{"type":"string"}}, ["painel","pergunta"], false, painel::perguntar),
        ("tempo_conjunto", "Conjunto em tempo real: listar, salvar {conjunto, campos:[{nome, tipo: texto|numero|data}], historico}, limpar, excluir", {"acao":{"type":"string","enum":["listar","salvar","limpar","excluir"]},"conjunto":{"type":"string"},"campos":{"type":"array","items":{"type":"object"}},"historico":{"type":"boolean"}}, ["acao"], true, painel::tempo),
        ("tempo_enviar", "Envia linhas a um conjunto em tempo real", {"conjunto":{"type":"string"},"linhas":{"type":"array","items":{"type":"object"}}}, ["conjunto","linhas"], true, painel::tempo_enviar),
        ("alertas_ver", "Alertas, avisos recebidos e assinaturas", {}, [], false, alertas::ver),
        ("alertas_fluxos", "Fluxos que um alerta pode rodar", {}, [], false, alertas::fluxos),
        ("alerta_salvar", "Cria ou altera alerta: {id?, nome, alvo:{painel,bloco} ou {relatorio,pagina,id,medida}, condicao: acima|abaixo, limite, frequencia: hora|dia, ligado, fluxo}", {"alerta":{"type":"object"}}, ["alerta"], true, alertas::salvar),
        ("alerta_excluir", "Exclui um alerta ou uma assinatura", {"id":{"type":"string"}}, ["id"], true, alertas::excluir),
        ("avisos_central", "Marca avisos como lidos ou os exclui; sem id vale para todos", {"acao":{"type":"string","enum":["lido","excluir"]},"id":{"type":"string"}}, ["acao"], true, alertas::central),
        ("aviso_arquivo", "Arquivo gerado por uma assinatura", {"id":{"type":"string"},"caminho":{"type":"string"},"sobrescrever":{"type":"boolean"}}, ["id"], false, alertas::arquivo),
        ("alertas_conferir", "Confere os alertas agora e gera as assinaturas vencidas", {"relatorio":{"type":"string","description":"relatório que acabou de atualizar"},"forcar":{"type":"boolean"}}, [], true, alertas::conferir),
        ("assinatura_salvar", "Cria ou altera assinatura: {id?, nome, relatorio ou painel, pagina?, formato: pdf|pptx|png, quando:{tipo: hora|dia|semana|mes|atualizacao, hora, dias, fuso}, inicio, fim, filtros, resumo_ia, ligada}. O arquivo fica numa pasta deste computador", {"assinatura":{"type":"object"}}, ["assinatura"], true, alertas::assinatura_salvar),
        ("assinatura_rodar", "Gera a assinatura agora", {"id":{"type":"string"}}, ["id"], true, alertas::assinatura_rodar),
        ("scorecards_listar", "Lista os scorecards de metas", {}, [], false, metas::listar),
        ("scorecard_ver", "Metas calculadas, com situação, progresso e histórico. no = {hierarquia, valores} mostra um ponto da hierarquia", {"scorecard":{"type":"string"},"busca":{"type":"string"},"situacoes":{"type":"array","items":{"type":"string"}},"dono":{"type":"string"},"no":{"type":"object"}}, ["scorecard"], false, metas::ver),
        ("scorecard_acao", "criar, renomear, duplicar, excluir, opcoes, colunas [{id,nome,oculta}], situacoes [{id,nome,cor}] ou restaurar, hierarquias [{nome, relatorio, niveis:[{tabela,coluna}]}], desfazer, refazer", {"scorecard":{"type":"string"},"acao":{"type":"string"},"novo":{"type":"string"},"opcoes":{"type":"object"},"colunas":{"type":"array","items":{"type":"object"}},"situacoes":{"type":"array","items":{"type":"object"}},"restaurar":{"type":"boolean"},"hierarquias":{"type":"array","items":{"type":"object"}}}, ["scorecard","acao"], true, metas::acao),
        ("meta_salvar", "Cria ou altera meta: {id?, pai, nome, dono, valor:{manual | conexao:{relatorio, campo, data?, filtros?} | acumula: soma|media|minimo|maximo}, alvo: igual, formato, inicio, vence, situacao, ciclo, regras:[{se:[{tipo: valor|percentual|data, op, v, dias}], junta: e|ou, situacao}], padrao, ref:{scorecard,id}}", {"scorecard":{"type":"string"},"meta":{"type":"object"},"posicao":{"type":"integer"}}, ["scorecard","meta"], true, metas::salvar),
        ("meta_excluir", "Exclui a meta e as submetas", {"scorecard":{"type":"string"},"id":{"type":"string"}}, ["scorecard","id"], true, metas::excluir),
        ("meta_andamento", "Registra, altera ou exclui um andamento: data, valor, alvo, situacao, nota", {"scorecard":{"type":"string"},"meta":{"type":"string"},"id":{"type":"string"},"data":{"type":"string"},"valor":{"type":"number"},"alvo":{"type":"number"},"situacao":{"type":"string"},"nota":{"type":"string"},"no":{"type":"object"},"excluir":{"type":"boolean"}}, ["scorecard","meta"], true, metas::andamento),
        ("indicador_pagina_salvar", "Guarda, atualiza, aplica, exclui, move ou agrupa um indicador (marcador): página, filtros, segmentações, ordem, o que está visível e a tela. opcoes: {dados, exibicao, pagina_atual, visuais:[ids]}", {"relatorio":{"type":"string"},"acao":{"type":"string","enum":["criar","atualizar","aplicar","excluir","renomear","mover","agrupar","opcoes"]},"id":{"type":"string"},"nome":{"type":"string"},"pagina":{"type":"string"},"opcoes":{"type":"object"},"grupo":{"type":"string"},"posicao":{"type":"integer"},"tela":{"type":"object","description":"Seleção e nível de detalhe da tela"},"leitor":{"type":"boolean"}}, ["relatorio","acao"], true, navega::marcador),
        ("imagem_web", "Baixa uma imagem da web para mostrar num visual, só de endereço já liberado em acesso_m (web:endereço). Sem permissão, devolve o caminho a liberar", {"url":{"type":"string"},"de_novo":{"type":"boolean","description":"Baixa outra vez, mesmo com cópia guardada"}}, ["url"], false, imagens::imagem_web),
        ("mapa_importar", "Guarda no relatório um arquivo de mapa (GeoJSON, TopoJSON, KML, WKT, SHP em ZIP ou CSV) para os visuais mapa e mapa_formas. Com url, o endereço precisa estar liberado em acesso_m (web:endereço)", {"relatorio":{"type":"string"},"arquivo":{"type":"string"},"conteudo_base64":{"type":"string"},"caminho":{"type":"string"},"url":{"type":"string"},"nome":{"type":"string"}}, ["relatorio"], true, mapa::mapa_importar),
        ("mapa_excluir", "Tira um arquivo de mapa do relatório e dos visuais que o usam", {"relatorio":{"type":"string"},"mapa":{"type":"string"}}, ["relatorio","mapa"], true, mapa::mapa_excluir),
        ("mapa_chaves", "Lista as propriedades de um mapa e os nomes que os dados podem usar. O mapa pronto dos estados do Brasil é br-blocos", {"relatorio":{"type":"string"},"mapa":{"type":"string"}}, ["relatorio","mapa"], false, mapa::mapa_chaves),
        ("resumir", "Escreve um resumo de um visual (id) ou da página, com números ligados aos dados. Devolve texto, rico e valores: para guardar, crie um visual narrativa com rico e valores", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"selecao":{"type":"array"}}, ["relatorio","pagina"], false, resumir),
        ("valor_texto", "Calcula o texto de um valor ligado aos dados: {campo, formato, filtros, eixo, pega: max_nome, max, min, variacao...}", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"valor":{"type":"object"}}, ["relatorio","valor"], false, valor_texto),
        ("explicar_anomalia", "Procura os campos que mais explicam uma anomalia de um gráfico de linha. ponto = posição no eixo; campos vazio procura em todos", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"ponto":{"type":"integer"},"campos":{"type":"array"},"selecao":{"type":"array"}}, ["relatorio","pagina","id","ponto"], false, explicar_anomalia),
        ("fluxos_do_bi", "Fluxos do app Fluxos que um botão do relatório pode rodar", {}, [], false, fluxos_do_bi),
        ("fluxo_disparar", "Roda o fluxo ligado a um botão do relatório. As linhas dos campos do botão, já filtradas, chegam na entrada 'linhas'", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"selecao":{"type":"array"}}, ["relatorio","pagina","id"], true, fluxo_disparar),
        ("consultar_visual", "Calcula um visual salvo (pagina + id) ou avulso (visual) e devolve dados e desenho em SVG", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"visual":{"type":"object"},"largura":{"type":"number"},"altura":{"type":"number"},"selecao":{"type":"array"},"destacar":{"type":"array"},"nivel":{"type":"integer"},"expandir":{"type":"boolean"},"caminho_detalhe":{"type":"array"},"busca":{"type":"string"},"sem_svg":{"type":"boolean"},"limite":{"type":"integer","description":"Máximo de linhas da tabela (padrão 1000, até 30000)"},"abertas":{"type":"array","items":{"type":"string"},"description":"Grupos da matriz fora do estado padrão: chave JSON da linha, ou c:chave da coluna. Sem isso, tudo aberto"},"arvore":{"type":"array","description":"Caminho da árvore de decomposição só para esta consulta"},"aba":{"type":"string","description":"influenciadores ou segmentos"},"item":{"type":"integer","description":"Fator ou segmento selecionado"},"so_influentes":{"type":"boolean"},"vista":{"type":"object","description":"Posição do mapa: lat, lon, zoom, giro, inclina"},"zoom":{"type":"object","description":"Janela de zoom de 0 a 1 por eixo: {x:[0,0.5], y:[0,1]}"}}, ["relatorio"], false, consultar_visual),
        ("valores_campo", "Valores distintos de uma coluna, para montar filtros", {"relatorio":{"type":"string"},"tabela":{"type":"string"},"coluna":{"type":"string"},"busca":{"type":"string"},"contar":{"type":"boolean","description":"Traz também quantas linhas têm cada valor"}}, ["relatorio","tabela","coluna"], false, valores_campo),
        ("filtro_url", "Lê um filtro no formato de endereço, como Vendas/Região eq 'Sul' and Vendas/Valor gt 10 (eq, ne, gt, ge, lt, le, in, contains, startswith; espaço no nome é _x0020_)", {"relatorio":{"type":"string"},"texto":{"type":"string"}}, ["relatorio","texto"], false, filtro::filtro_endereco),
        ("opcoes_salvar", "Opções do relatório; null apaga. inicial (id da página que abre primeiro), filtros_aplicar, filtros_travar_tipo, guardar_leitor, personalizar, painel_filtros {leitor, aberto, busca, largura, titulo_tam, fundo, texto, borda, livre, usado, cartao_borda}", {"relatorio":{"type":"string"},"opcoes":{"type":"object"}}, ["relatorio","opcoes"], true, filtro::opcoes_salvar),
        ("leitor_ver", "Escolhas feitas no modo de leitura, que não mudam o relatório", {"relatorio":{"type":"string"}}, ["relatorio"], false, filtro::leitor_ver),
        ("leitor_redefinir", "Volta a leitura ao que o autor deixou", {"relatorio":{"type":"string"}}, ["relatorio"], true, filtro::leitor_redefinir),
        ("detalhe_destinos", "Páginas de detalhamento de outros relatórios que aceitam estes campos", {"relatorio":{"type":"string"},"campos":{"type":"array","items":{"type":"object"}}}, ["relatorio","campos"], false, navega::destinos),
        ("desenhar_pagina", "Desenho SVG de uma página inteira, com filtros a mais; usado na dica de página", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"celular":{"type":"boolean","description":"layout de celular"},"selecao":{"type":"array","items":{"type":"object"}}}, ["relatorio","pagina"], false, navega::desenhar),
        ("exportar_visual", "Imagem PNG de um visual, com título e legenda", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"selecao":{"type":"array","items":{"type":"object"}},"caminho":{"type":"string"},"sobrescrever":{"type":"boolean"}}, ["relatorio","pagina","id"], false, exportar_visual),
        ("avisos_ver", "Avisos do relatório que valem agora", {"relatorio":{"type":"string"},"selecao":{"type":"array","items":{"type":"object"}}}, ["relatorio"], false, navega::avisos),
        ("avisos_salvar", "Define os avisos do relatório. Cada um: {campo:{medida} ou {tabela,coluna}, tipo: info|alerta, texto (quando a medida só diz verdadeiro), filtros, desligado}", {"relatorio":{"type":"string"},"avisos":{"type":"array","items":{"type":"object"}}}, ["relatorio","avisos"], true, navega::avisos_salvar),
        ("gravar_dados", "Aciona um botão que grava no app Dados. A ação fica no formato.dados do botão: {tabela, operacao: criar|alterar|excluir, registro: fonte, valores:[{coluna, fonte}], sucesso}. Fonte: {tipo: fixo|campo|segmentacao, valor|campo|visual, padrao, obrigatorio}", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"selecao":{"type":"array","items":{"type":"object"}}}, ["relatorio","pagina","id"], true, navega::gravar),
        ("exportar", "Exporta páginas do relatório em png, svg, pdf ou html", {"relatorio":{"type":"string"},"formato":{"type":"string","enum":["png","svg","pdf","html"]},"pagina":{"type":"string","description":"id; pdf e html sem página exportam todas"},"caminho":{"type":"string"},"sobrescrever":{"type":"boolean"}}, ["relatorio","formato"], false, exportar),
        ("exportar_dados", "Exporta dados de um visual, de uma tabela ou de uma consulta DAX em csv, xlsx ou json", {"relatorio":{"type":"string"},"formato":{"type":"string","enum":["csv","xlsx","json"]},"pagina":{"type":"string"},"id":{"type":"string"},"tabela":{"type":"string"},"dax":{"type":"string"},"caminho":{"type":"string"},"sobrescrever":{"type":"boolean"}}, ["relatorio","formato"], false, exportar_dados),
        ("ia_narrativa", "IA local: escreve um resumo dos números de uma página ou visual", {"relatorio":{"type":"string"},"pagina":{"type":"string"},"id":{"type":"string"},"pedido":{"type":"string"}}, ["relatorio","pagina"], false, ia_narrativa),
        ("ia_perguntar", "Pergunta em português que vira um visual (reconhece campos pelo nome; usa a IA local quando não reconhece)", {"relatorio":{"type":"string"},"pergunta":{"type":"string"}}, ["relatorio","pergunta"], false, ia_perguntar),
    ] }
}

// ---------- relatório ----------
fn listar(c: &Ctx, _: &Value) -> Result<Value> { alertas::vigia(c); Ok(json!({"relatorios": Loja::new(c).listar()})) }
fn pagina_nova(nome: &str) -> Value { json!({"id": novo_id("p"), "nome": nome, "largura": 1280, "altura": 720, "visuais": [], "filtros": []}) }
/// Relatório vazio com este nome.
pub fn criar_em(c: &Ctx, n: &str) -> Result<()> { filtro::esquece(c, n); Loja::new(c).criar(n, &json!({"consultas": [], "tabelas": [], "colunas": [], "medidas": [], "relacoes": [], "config": {}, "config_tabelas": {}, "paginas": [pagina_nova("Página 1")], "filtros": [], "tema": {}, "marcadores": []})) }
/// Relê do disco as fontes importadas por caminho.
pub fn reler(c: &Ctx, relatorio: &str) -> Result<Value> { atualizar(c, &json!({"relatorio": relatorio})) }
fn criar(c: &Ctx, a: &Value) -> Result<Value> {
    criar_em(c, s(a, "nome")?.trim())?;
    abrir(c, a)
}
fn abrir(c: &Ctx, a: &Value) -> Result<Value> {
    let l = Loja::new(c); let n = s(a, "nome")?; let mut d = l.ler(n)?; if a["leitor"] == true { filtro::aplica(c, n, &mut d) } let m = modelo::carregar_como(&d, &c.dir, &a["como"])?;
    let mut r = m.resumo();
    for t in d["consultas"].as_array().into_iter().flatten() { if t["carregar"].as_bool() == Some(false) { continue } if let Some(x) = r["tabelas"].as_array_mut().and_then(|v| v.iter_mut().find(|x| x["nome"] == t["nome"])) { x["consulta"] = json!(true) } }
    Ok(json!({"nome": n, "doc": d, "modelo": r, "historico": l.historico(n), "visuais": VISUAIS, "estilos_tema": tema::para_tela(&d), "scorecards": metas::loja(&c.dir).listar().iter().map(|x| x["nome"].clone()).collect::<Vec<_>>()}))
}
fn renomear(c: &Ctx, a: &Value) -> Result<Value> { let (de, para) = (s(a, "nome")?, s(a, "novo")?.trim()); Loja::new(c).renomear(de, para)?; filtro::leva(c, de, para); painel::leva(c, de, para)?; Ok(json!({"ok": true})) }
fn duplicar(c: &Ctx, a: &Value) -> Result<Value> { Loja::new(c).duplicar(s(a, "nome")?, s(a, "novo")?.trim())?; Ok(json!({"ok": true})) }
fn excluir(c: &Ctx, a: &Value) -> Result<Value> { Loja::new(c).excluir(s(a, "nome")?)?; Ok(json!({"ok": true})) }
fn desfazer(c: &Ctx, a: &Value) -> Result<Value> { Ok(json!({"feito": Loja::new(c).desfazer(s(a, "nome")?)?})) }
fn refazer(c: &Ctx, a: &Value) -> Result<Value> { Ok(json!({"feito": Loja::new(c).refazer(s(a, "nome")?)?})) }
fn exportar_relatorio(c: &Ctx, a: &Value) -> Result<Value> {
    use base64::Engine; let n = s(a, "nome")?; let d = Loja::new(c).ler(n)?; let mut f = serde_json::Map::new();
    for m in lista(&d, "mapas") { let id = txt(m, "id"); f.insert(id.into(), json!(base64::engine::general_purpose::STANDARD.encode(std::fs::read(c.dir.join("fontes").join(so_core::safe_name(id)?))?))); }
    for q in lista(&d, "consultas") { let id = txt(&q["fonte"], "id"); if !id.is_empty() { f.insert(id.into(), json!(base64::engine::general_purpose::STANDARD.encode(std::fs::read(c.dir.join("fontes").join(so_core::safe_name(id)?))?))); } }
    saida(a, &format!("{n}.sobi"), "application/json", json!({"superoffice_bi": 1, "nome": n, "doc": d, "fontes": f}).to_string().as_bytes())
}
fn importar_relatorio(c: &Ctx, a: &Value) -> Result<Value> {
    use base64::Engine; let (arq, b) = entrada(a)?; let v: Value = serde_json::from_slice(&b).context("não é um arquivo .sobi")?; if v["superoffice_bi"] != 1 || !v["doc"]["paginas"].is_array() { bail!("não é um arquivo .sobi") }
    for (id, x) in v["fontes"].as_object().into_iter().flatten() { let b = base64::engine::general_purpose::STANDARD.decode(x.as_str().unwrap_or("")).context("fonte corrompida")?; so_core::save(&c.dir.join("fontes").join(so_core::safe_name(id)?), &b)? }
    let l = Loja::new(c); let n = [txt(a, "nome"), txt(&v, "nome"), arq.trim_end_matches(".sobi")].into_iter().find(|x| !x.is_empty()).unwrap_or("Relatório").to_owned(); let n = l.livre(&n); l.criar(&n, &v["doc"])?; Ok(json!({"nome": n}))
}
fn rel<'a>(a: &'a Value) -> Result<&'a str> { s(a, "relatorio") }
fn doc(c: &Ctx, a: &Value) -> Result<Value> { Loja::new(c).ler(rel(a)?) }
fn com_modelo(c: &Ctx, a: &Value) -> Result<(Value, std::sync::Arc<Modelo>)> { imagens::pasta(&c.dir); let mut d = doc(c, a)?; if a["leitor"] == true { filtro::aplica(c, rel(a)?, &mut d) } tema::veste(&mut d); if a["celular"] == true { for p in arr(&mut d, "paginas") { *p = celular::pagina(p) } } let m = modelo::carregar_como(&d, &c.dir, &a["como"])?; Ok((d, m)) }
fn arr<'a>(d: &'a mut Value, k: &str) -> &'a mut Vec<Value> { if !d[k].is_array() { d[k] = json!([]) } d[k].as_array_mut().unwrap() }

// ---------- dados ----------
fn le_fonte(c: &Ctx, id: &str) -> Result<Vec<u8>> { std::fs::read(c.dir.join("fontes").join(so_core::safe_name(id)?)).context("o arquivo de origem não está mais guardado") }
fn guarda_fonte(c: &Ctx, b: &[u8]) -> Result<String> { let id = novo_id("f"); so_core::save(&c.dir.join("fontes").join(&id), b)?; Ok(id) }
fn tipo_arq(n: &str) -> Result<&'static str> { Ok(match n.rsplit('.').next().unwrap_or("").to_lowercase().as_str() { "csv" | "txt" | "tsv" => "csv", "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" => "xlsx", "json" => "json", x => bail!("extensão não suportada: {x}. Use csv, txt, xlsx, xls, ods ou json") }) }
fn previa(_: &Ctx, a: &Value) -> Result<Value> {
    let (n, b) = entrada(a)?; let mut abas = vec![];
    let t = match tipo_arq(&n)? { "csv" => tb::csv(&b, txt(a, "separador").bytes().next())?, "xlsx" => { let (t, ab) = tb::xlsx(&b, a["aba"].as_str())?; abas = ab; t } _ => tb::de_json(&serde_json::from_slice(&b).context("JSON inválido")?)? };
    let mut r = t.json(0, 50); r["abas"] = json!(abas); r["arquivo"] = json!(n); Ok(r)
}
fn nome_livre(d: &Value, n: &str) -> String { let n = n.trim().replace(['[', ']', '\''], ""); let n = if n.is_empty() { "Tabela".to_owned() } else { n }; let us = |x: &str| ["consultas", "tabelas"].iter().any(|k| lista(d, k).iter().any(|q| igual(txt(q, "nome"), x))); if !us(&n) { return n } (2..).map(|i| format!("{n} ({i})")).find(|x| !us(x)).unwrap_or_default() }
fn importar(c: &Ctx, a: &Value) -> Result<Value> {
    let (arq, b) = entrada(a)?; let tipo = tipo_arq(&arq)?; let id = guarda_fonte(c, &b)?; let base = arq.rsplit_once('.').map_or(&*arq, |x| x.0).to_owned();
    let abas: Vec<Option<String>> = if tipo == "xlsx" { let l: Vec<String> = lista(a, "abas").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); if l.is_empty() { vec![Some(tb::xlsx(&b, None)?.1[0].clone())] } else { l.into_iter().map(Some).collect() } } else { vec![None] };
    let mut novas = vec![];
    for aba in abas {
        let mut f = json!({"tipo": tipo, "id": id, "arquivo": arq}); if let Some(x) = &aba { f["aba"] = json!(x) } if let Some(p) = a["caminho"].as_str() { f["caminho"] = json!(p) } if !txt(a, "separador").is_empty() { f["separador"] = a["separador"].clone() }
        let t = modelo::fonte(&f, &c.dir)?; let mut et = vec![];
        let cab = a["cabecalho"].as_bool().unwrap_or(tipo == "csv" || tipo == "xlsx" && t.rows.first().is_some_and(|r| r.iter().all(|v| matches!(v, V::Str(_)))));
        let mut t = t; if cab && tipo != "json" { let e = json!({"tipo": "promover_cabecalhos"}); t = tb::etapa(t, &e, &|_| bail!(""))?; et.push(e) }
        let tp = tb::detectar(&t); if !tp.is_empty() { et.push(json!({"tipo": "tipos", "colunas": tp})) }
        let nome = if !txt(a, "nome").is_empty() { txt(a, "nome").to_owned() } else { match &aba { Some(x) if !["plan1", "planilha1", "sheet1"].contains(&&*x.to_lowercase()) => x.clone(), _ => base.clone() } };
        novas.push(json!({"nome": nome, "fonte": f, "etapas": et, "carregar": true}));
    }
    adicionar_consultas(c, a, novas)
}
fn adicionar_consultas(c: &Ctx, a: &Value, novas: Vec<Value>) -> Result<Value> {
    Loja::new(c).editar(rel(a)?, |d| {
        let mut nomes = vec![]; for mut q in novas { let n = nome_livre(d, txt(&q, "nome")); q["nome"] = json!(n); arr(d, "consultas").push(q); nomes.push(n) }
        for n in &nomes { modelo::avaliar(d, n, usize::MAX, &c.dir)?; }
        let r = detecta(d, c, Some(&nomes))?; Ok(json!({"tabelas": nomes, "relacoes": r}))
    })
}
fn inserir(c: &Ctx, a: &Value) -> Result<Value> {
    let cols: Vec<String> = lista(a, "colunas").iter().map(|x| x.as_str().unwrap_or("").to_owned()).collect(); if cols.is_empty() { bail!("informe as colunas") }
    let n = cols.len(); let mut t = Tab::new(cols); for l in lista(a, "linhas") { let mut r: Vec<V> = l.as_array().ok_or_else(|| anyhow!("cada linha é uma lista"))?.iter().map(|x| if x.as_str() == Some("") { V::Null } else { tb::de_js(x, false) }).collect(); r.resize(n, V::Null); t.rows.push(r) }
    let id = guarda_fonte(c, tb::guardar(&t).to_string().as_bytes())?; let tp = tb::detectar(&t);
    adicionar_consultas(c, a, vec![json!({"nome": s(a, "nome")?, "fonte": {"tipo": "tabela", "id": id}, "etapas": if tp.is_empty() { vec![] } else { vec![json!({"tipo": "tipos", "colunas": tp})] }, "carregar": true})])
}
fn conectar(c: &Ctx, a: &Value) -> Result<Value> { let t = s(a, "tabela")?; de_dados(&c.dir, t)?; adicionar_consultas(c, a, vec![json!({"nome": if txt(a, "nome").is_empty() { t } else { txt(a, "nome") }, "fonte": {"tipo": "dados", "tabela": t}, "etapas": [], "carregar": true})]) }
/// Tabela do app Dados como fonte. `dir` é a pasta do BI.
/// Variáveis de ambiente como tabela de origem, sem as secretas.
pub const AMBIENTE: &str = "variaveis_de_ambiente";
pub fn de_dados(dir: &Path, t: &str) -> Result<Tab> {
    if let Some(n) = t.strip_prefix("tempo:") { return painel::tempo_tab(dir, n) }
    if crate::fx::igual(t, AMBIENTE) { let c = Ctx { dir: dir.parent().ok_or_else(|| anyhow!("pasta de dados inválida"))?.join("fluxos"), headless: true }; let l: Vec<Value> = crate::fluxos::ambiente_todas(&c).into_iter().map(|(n, v)| json!({"nome": n, "valor": match v { Value::String(s) => s, Value::Null => String::new(), v => v.to_string() }})).collect(); if l.is_empty() { bail!("nenhuma variável de ambiente foi criada") } return tb::de_json(&json!(l)) }
    let b = crate::dados::banco::Bd::em(dir.parent().ok_or_else(|| anyhow!("pasta de dados inválida"))?.join("dados"))?; crate::dados::tabela_plana(&b, &b.def(t)?, &json!({"n": 1_000_000}), true)
}
pub fn tabelas_dados(dir: &Path) -> Result<Vec<String>> { Ok(crate::dados::banco::Bd::em(dir.parent().ok_or_else(|| anyhow!("pasta de dados inválida"))?.join("dados"))?.defs()?.iter().map(|d| txt(d, "nome").to_owned()).chain(dir.parent().filter(|p| p.join("fluxos/ambiente.json").exists()).map(|_| AMBIENTE.to_owned())).collect()) }
/// Arquivo solto (CSV, XLSX, JSON) já com cabeçalho e tipos detectados.
pub fn arquivo_tab(n: &str, b: &[u8]) -> Result<Tab> {
    let tipo = tipo_arq(n)?; let nada = |_: &str| -> Result<Tab> { bail!("sem outra consulta") };
    let mut t = match tipo { "csv" => tb::csv(b, None)?, "xlsx" => tb::xlsx(b, None)?.0, _ => tb::de_json(&serde_json::from_slice(b).context("JSON inválido")?)? };
    if tipo != "json" { t = tb::etapa(t, &json!({"tipo": "promover_cabecalhos"}), &nada)? }
    let tp = tb::detectar(&t); if tp.is_empty() { Ok(t) } else { tb::etapa(t, &json!({"tipo": "tipos", "colunas": tp}), &nada) }
}
fn atualizar(c: &Ctx, a: &Value) -> Result<Value> {
    imagens::renova(c)?;
    let (mut ok, mut er) = (vec![], vec![]);
    Loja::new(c).editar(rel(a)?, |d| {
        modelo::vira_epoca(); let so = lista(a, "consultas").to_vec(); for q in arr(d, "consultas") { let n = txt(q, "nome").to_owned(); if so.is_empty() && q["atualizar"] == false || !so.is_empty() && !so.contains(&q["nome"]) { continue } let Some(p) = q["fonte"]["caminho"].as_str().map(str::to_owned) else { continue }; match entrada(&json!({"caminho": p})).and_then(|(_, b)| guarda_fonte(c, &b)) { Ok(id) => { q["fonte"]["id"] = json!(id); ok.push(n) } Err(e) => er.push(json!({"onde": n, "erro": e.to_string()})) } }
        Ok(())
    })?;
    let av = alertas::conferir(c, &json!({"relatorio": rel(a)?})).unwrap_or_else(|e| json!({"erros": [{"erro": e.to_string()}]})); Ok(json!({"atualizadas": ok, "erros": er, "avisos": av}))
}
fn ver_consulta(c: &Ctx, a: &Value) -> Result<Value> {
    let d = doc(c, a)?; let n = s(a, "consulta")?; let q = modelo::consulta(&d, n)?; let ate = a["ate"].as_u64().map_or(usize::MAX, |x| x as usize); let tot = lista(q, "etapas").len().min(ate); let t0 = std::time::Instant::now();
    let mut r = match modelo::avaliar(&d, n, ate, &c.dir) { Ok(t) => { let mut r = t.json(a["de"].as_u64().unwrap_or(0) as usize, a["n"].as_u64().unwrap_or(100).min(1000) as usize); if a["perfil"].as_bool() == Some(true) { r["perfil"] = tb::perfil(&if a["amostra"].as_u64().is_some_and(|k| (k as usize) < t.rows.len()) { let mut u = Tab::new(t.cols.clone()); u.tipos = t.tipos.clone(); u.rows = t.rows.iter().take(a["amostra"].as_u64().unwrap_or(1000) as usize).cloned().collect(); u } else { (*t).clone() }) } r }
        // Erro da linguagem M vem descrito, para a tela mostrar a etapa e oferecer a permissão.
        Err(e) if e.is::<passos::Falha>() => json!({"colunas": [], "tipos": [], "total": 0, "linhas": [], "forma": "erro", "erro": editor::erro_js(&e)}), Err(e) => return Err(e) };
    r["ms"] = json!(t0.elapsed().as_millis() as u64); r["etapas"] = q["etapas"].clone(); r["fonte"] = q["fonte"].clone(); let mut nn = gera::nomes(q); if !txt(&q["fonte"], "nome_etapa").is_empty() { nn[0] = txt(&q["fonte"], "nome_etapa").into() } r["nomes"] = json!(nn);
    if a["formula"] != false { r["formula"] = json!(passos::formula(&d, q, tot, &c.dir)) } Ok(r)
}
fn salvar_etapas(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "consulta")?; if !a["etapas"].is_array() { bail!("'etapas' é uma lista") }
    Loja::new(c).editar(rel(a)?, |d| { let q = arr(d, "consultas").iter_mut().find(|q| igual(txt(q, "nome"), n)).ok_or_else(|| anyhow!("consulta não encontrada: {n}"))?; let nome = txt(q, "nome").to_owned(); let nova = a["etapas"].as_array().filter(|l| l.len() == lista(q, "etapas").len() + 1).and_then(|l| l.last()).filter(|e| txt(e, "tipo") == "renomear").cloned(); passos::arruma(q, lista(a, "etapas")); let t = modelo::avaliar(d, n, usize::MAX, &c.dir)?; if let Some(e) = nova { renomeia_coluna(d, &nome, txt(&e, "coluna"), txt(&e, "novo").trim()) } Ok(json!({"colunas": t.cols, "tipos": t.tipos, "linhas": t.rows.len()})) })
}
/// Troca `Tabela[Coluna]` (e `[Coluna]` quando a fórmula é de uma coluna da própria tabela) sem mexer em textos.
fn troca_coluna(f: &str, t: &str, de: &str, para: &str, local: bool) -> String {
    let c: Vec<char> = f.chars().collect(); let (mut o, mut i, mut ant) = (String::new(), 0, String::new());
    while i < c.len() {
        let x = c[i]; let st = i; let ate = |i: usize, z: char| { let mut j = i + 1; while j < c.len() && c[j] != z { j += 1 } (j + 1).min(c.len()) };
        if x == '"' { i = ate(i, '"'); o.extend(&c[st..i]); ant.clear() }
        else if x == '[' { i = ate(i, ']'); let n: String = c[st + 1..(i - 1).max(st + 1)].iter().collect(); let meu = if ant.is_empty() { local } else { igual(&ant, t) }; match novo_nome(&n, de, para).filter(|_| meu) { Some(n) => { o.push('['); o += &n; o.push(']') } None => o.extend(&c[st..i]) } ant.clear() }
        else if x == '\'' { i = ate(i, '\''); ant = c[st + 1..(i - 1).max(st + 1)].iter().collect(); o.extend(&c[st..i]) }
        else if x.is_alphabetic() || x == '_' { while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1 } ant = c[st..i].iter().collect(); o += &ant }
        else { o.push(x); i += 1; ant.clear() }
    }
    o
}
/// Nome da coluna depois da troca; as partes de data ("Data.Ano") acompanham.
fn novo_nome(n: &str, de: &str, para: &str) -> Option<String> { if igual(n, de) { Some(para.into()) } else { n.strip_prefix(de).filter(|r| r.starts_with('.')).map(|r| format!("{para}{r}")) } }
fn renomeia_coluna(d: &mut Value, t: &str, de: &str, para: &str) {
    for k in ["paginas", "relacoes", "filtros", "marcadores", "avisos"] { anda(&mut d[k], &|m| if m.get("tabela").and_then(Value::as_str).is_some_and(|x| igual(x, t)) { if let Some(n) = m.get("coluna").and_then(Value::as_str).and_then(|c| novo_nome(c, de, para)) { m.insert("coluna".into(), json!(n)); } }) }
    objetos::formulas(d, &|f, dono| troca_coluna(f, t, de, para, dono.is_some_and(|x| igual(x, t))));
    for h in arr(d, "hierarquias") { if igual(txt(h, "tabela"), t) { for n in arr(h, "niveis") { if let Some(x) = n.as_str().and_then(|x| novo_nome(x, de, para)) { *n = json!(x) } } } }
    for p in arr(d, "papeis") { objetos::troca_chave(&mut p["objetos"], &format!("{t}[{de}]"), &format!("{t}[{para}]")) }
    if d["config_tabelas"][t]["tabela_de_datas"].as_str().is_some_and(|x| igual(x, de)) { d["config_tabelas"][t]["tabela_de_datas"] = json!(para) }
    if let Some(m) = d["config"][t].as_object_mut() { if let Some(v) = m.remove(de) { m.insert(para.into(), v); } for v in m.values_mut() { if v["ordenar_por"].as_str().is_some_and(|x| igual(x, de)) { v["ordenar_por"] = json!(para) } } }
}
/// Troca o nome da tabela dentro de uma fórmula DAX, respeitando textos entre aspas.
fn troca_tabela(f: &str, de: &str, para: &str) -> String {
    let c: Vec<char> = f.chars().collect(); let (mut o, mut i) = (String::new(), 0);
    while i < c.len() {
        let x = c[i];
        if x == '"' || x == '[' { let z = if x == '"' { '"' } else { ']' }; let st = i; i += 1; while i < c.len() && c[i] != z { i += 1 } i = (i + 1).min(c.len()); o.extend(&c[st..i]) }
        else if x == '\'' { let st = i; i += 1; while i < c.len() && c[i] != '\'' { i += 1 } let n: String = c[st + 1..i.min(c.len())].iter().collect(); i = (i + 1).min(c.len()); if igual(&n, de) { o += &format!("'{para}'") } else { o += &format!("'{n}'") } }
        else if x.is_alphabetic() || x == '_' { let st = i; while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1 } let n: String = c[st..i].iter().collect(); if igual(&n, de) && c.get(i) != Some(&'(') { o += &format!("'{para}'") } else { o += &n } }
        else { o.push(x); i += 1 }
    }
    o
}
fn anda(v: &mut Value, f: &dyn Fn(&mut serde_json::Map<String, Value>)) { match v { Value::Object(m) => { f(m); for x in m.values_mut() { anda(x, f) } } Value::Array(l) => l.iter_mut().for_each(|x| anda(x, f)), _ => {} } }
fn renomeia_tabela(d: &mut Value, de: &str, para: &str) {
    for k in ["paginas", "relacoes", "filtros", "marcadores", "avisos", "medidas", "colunas"] { anda(&mut d[k], &|m| if m.get("tabela").and_then(Value::as_str).is_some_and(|x| igual(x, de)) { m.insert("tabela".into(), json!(para)); }) }
    objetos::formulas(d, &|f, _| troca_tabela(f, de, para));
    for h in arr(d, "hierarquias") { if igual(txt(h, "tabela"), de) { h["tabela"] = json!(para) } }
    for p in arr(d, "papeis") { objetos::troca_chave(&mut p["tabelas"], de, para); let ks: Vec<String> = p["objetos"].as_object().into_iter().flatten().map(|x| x.0.clone()).collect(); for k in ks { let (t, r) = k.split_once('[').map_or((&*k, String::new()), |(a, b)| (a, format!("[{b}"))); if igual(t, de) { objetos::troca_chave(&mut p["objetos"], &k, &format!("{para}{r}")) } } }
    for k in ["config", "config_tabelas"] { if let Some(m) = d[k].as_object_mut() { if let Some(v) = m.remove(de) { m.insert(para.into(), v); } } }
    for q in arr(d, "consultas") { passos::renomeia(q, de, para) }
}
fn consulta_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let (n, ac) = (s(a, "consulta")?, s(a, "acao")?);
    Loja::new(c).editar(rel(a)?, |d| {
        let i = lista(d, "consultas").iter().position(|q| igual(txt(q, "nome"), n)).ok_or_else(|| anyhow!("consulta não encontrada: {n}"))?; let n = txt(&d["consultas"][i], "nome").to_owned();
        match ac {
            "renomear" => { let nv = s(a, "novo")?.trim(); if nv.is_empty() || nv.contains(['[', ']', '\'', '"']) { bail!("nome de tabela inválido") } if !igual(nv, &n) && nome_livre(d, nv) != nv { bail!("já existe '{nv}'") } d["consultas"][i]["nome"] = json!(nv); renomeia_tabela(d, &n, nv); Ok(json!({"nome": nv})) }
            "duplicar" | "referenciar" => { let nv = nome_livre(d, if txt(a, "novo").is_empty() { &n } else { txt(a, "novo") }); let mut q = d["consultas"][i].clone(); q["nome"] = json!(nv); if ac == "referenciar" { q["fonte"] = json!({"tipo": "consulta", "nome": n}); q["etapas"] = json!([]) } arr(d, "consultas").push(q); Ok(json!({"nome": nv})) }
            "carregar" | "nao_carregar" => { d["consultas"][i]["carregar"] = json!(ac == "carregar"); Ok(json!({"nome": n})) }
            "atualizar" | "nao_atualizar" => { d["consultas"][i]["atualizar"] = json!(ac == "atualizar"); Ok(json!({"nome": n})) } "grupo" => { d["consultas"][i]["grupo"] = json!(txt(a, "novo").trim()); Ok(json!({"nome": n})) } "descricao" => { d["consultas"][i]["descricao"] = json!(txt(a, "novo")); Ok(json!({"nome": n})) }
            "mover" => { let v = arr(d, "consultas"); let q = v.remove(i); let k = a["posicao"].as_u64().map_or(v.len(), |x| (x as usize).min(v.len())); v.insert(k, q); Ok(json!({"nome": n})) } _ => bail!("ação desconhecida: {ac}"),
        }
    })
}
fn excluir_modelo(c: &Ctx, a: &Value) -> Result<Value> {
    let (t, n) = (s(a, "tipo")?, s(a, "nome")?); let k = match t { "consulta" => "consultas", "tabela" => "tabelas", "coluna" => "colunas", "medida" => "medidas", _ => bail!("tipo desconhecido: {t}") };
    Loja::new(c).editar(rel(a)?, |d| {
        if t == "consulta" { if let Some(q) = lista(d, "consultas").iter().find(|q| passos::citadas(d, q, usize::MAX).iter().any(|x| igual(x, n))) { bail!("'{n}' é usada pela consulta '{}'", txt(q, "nome")) } }
        let v = arr(d, k); let q = v.len(); v.retain(|x| !(igual(txt(x, "nome"), n) && (t != "coluna" || igual(txt(x, "tabela"), txt(a, "tabela"))))); if v.len() == q { bail!("{t} não encontrada: {n}") }
        if t == "consulta" || t == "tabela" { arr(d, "relacoes").retain(|r| !igual(txt(&r["de"], "tabela"), n) && !igual(txt(&r["para"], "tabela"), n)); for k in ["medidas", "colunas"] { arr(d, k).retain(|m| !igual(txt(m, "tabela"), n)) } }
        Ok(json!({"ok": true}))
    })
}

// ---------- modelo ----------
fn dados_tabela(c: &Ctx, a: &Value) -> Result<Value> {
    let (_, m) = com_modelo(c, a)?; let n = s(a, "tabela")?; let t = &m.tabs[m.tab(n).ok_or_else(|| anyhow!("tabela não encontrada: {n}"))?]; let cs: Vec<usize> = (0..t.cols.len()).filter(|&i| t.cols[i].auto_de.is_none()).collect();
    let b = txt(a, "busca").to_lowercase(); let mut r: Vec<usize> = (0..t.n).filter(|&l| b.is_empty() || cs.iter().any(|&c| t.cols[c].v(l).txt().to_lowercase().contains(&b))).collect();
    if !txt(a, "ordenar").is_empty() { let k = t.col(txt(a, "ordenar")).ok_or_else(|| anyhow!("coluna não encontrada"))?; let d = a["desc"].as_bool() == Some(true); r.sort_by(|x, y| { let o = tb::ord(t.cols[k].v(*x), t.cols[k].v(*y)); if d { o.reverse() } else { o } }) }
    Ok(json!({"colunas": cs.iter().map(|&i| t.cols[i].nome.clone()).collect::<Vec<_>>(), "tipos": cs.iter().map(|&i| t.cols[i].tipo.clone()).collect::<Vec<_>>(), "total": r.len(), "linhas": r.iter().skip(a["de"].as_u64().unwrap_or(0) as usize).take(a["n"].as_u64().unwrap_or(100).min(1000) as usize).map(|&l| cs.iter().map(|&c| { let v = t.cols[c].v(l); if t.cols[c].formato.is_empty() { json!(v.txt()) } else { json!(crate::fmt::formatar(v, &t.cols[c].formato)) } }).collect::<Vec<_>>()).collect::<Vec<_>>()}))
}
fn nome_campo(n: &str) -> Result<&str> { let n = n.trim(); if n.is_empty() || n.contains(['[', ']']) { bail!("nome inválido") } Ok(n) }
fn medida_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let (t, n, f) = (s(a, "tabela")?, nome_campo(s(a, "nome")?)?, s(a, "formula")?.trim()); let ant = if txt(a, "nome_antigo").is_empty() { n } else { txt(a, "nome_antigo") };
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let ti = m.tab(t).ok_or_else(|| anyhow!("tabela não encontrada: {t}"))?;
        if !igual(n, ant) && m.med(n).is_some() { bail!("já existe a medida '{n}'") } if m.tabs[ti].col(n).is_some() { bail!("a tabela {t} já tem uma coluna '{n}'") }
        let v = arr(d, "medidas"); let i = v.iter().position(|x| igual(txt(x, "nome"), ant)); let mut x = i.map_or(json!({}), |i| v[i].clone());
        x["tabela"] = json!(m.tabs[ti].nome); x["nome"] = json!(n); x["formula"] = json!(f); for k in ["formato", "oculta", "formato_dax", "descricao", "pasta", "categoria", "sinonimos", "detalhe"] { if !a[k].is_null() { x[k] = a[k].clone() } }
        for (k, n) in [("formato_dax", "formato dinâmico"), ("detalhe", "linhas de detalhe")] { let f = txt(&x, k); if !f.trim().is_empty() { crate::lang::parse(f, crate::lang::Lang::Dax).map_err(|e| anyhow!("{n}: {e}"))?; } }
        match i { Some(i) => v[i] = x, None => v.push(x) }
        if i.is_some() && ant != n { let (de, pa) = (format!("[{ant}]"), format!("[{n}]")); objetos::formulas(d, &|f, _| f.replace(&de, &pa)); for k in ["paginas", "filtros"] { anda(&mut d[k], &|m| if m.get("medida").and_then(Value::as_str).is_some_and(|x| igual(x, ant)) { m.insert("medida".into(), json!(n)); }) } }
        let m = modelo::carregar(d, &c.dir)?; let i = m.med(n).ok_or_else(|| anyhow!("medida não gravada"))?; if let Err(e) = &m.meds[i].ast { bail!("{e}") }
        let ev = dax::Ev::new(&m); let v = ev.medida(i, &Default::default())?; Ok(json!({"nome": n, "valor_total": v.js(), "texto": crate::fmt::formatar(&v, &ev.mascara(i, &Default::default()).unwrap_or_else(|| m.meds[i].formato.clone()))}))
    })
}
fn erro_de(m: &Modelo, onde: &str) -> Result<()> { if let Some(e) = m.erros.iter().find(|e| igual(txt(e, "onde"), onde)) { bail!("{}", txt(e, "erro")) } Ok(()) }
fn coluna_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let (t, n, f) = (s(a, "tabela")?, nome_campo(s(a, "nome")?)?, s(a, "formula")?.trim()); let ant = if txt(a, "nome_antigo").is_empty() { n } else { txt(a, "nome_antigo") };
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let ti = m.tab(t).ok_or_else(|| anyhow!("tabela não encontrada: {t}"))?; let t = m.tabs[ti].nome.clone(); let i = lista(d, "colunas").iter().position(|x| igual(txt(x, "nome"), ant) && igual(txt(x, "tabela"), &t));
        if (i.is_none() || !igual(n, ant)) && m.tabs[ti].col(n).is_some() { bail!("a tabela {t} já tem a coluna '{n}'") }
        if i.is_some() && n != ant { renomeia_coluna(d, &t, ant, n) } let v = arr(d, "colunas"); let x = json!({"tabela": t, "nome": n, "formula": f}); match i { Some(i) => v[i] = x, None => v.push(x) }
        let m = modelo::carregar(d, &c.dir)?; erro_de(&m, &format!("coluna {t}[{n}]"))?; let (a, b) = m.campo(&t, n)?; Ok(json!({"nome": n, "tipo": m.tabs[a].cols[b].tipo, "amostra": (0..m.tabs[a].n.min(5)).map(|l| m.tabs[a].cols[b].v(l).js()).collect::<Vec<_>>()}))
    })
}
fn tabela_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let (n, f) = (nome_campo(s(a, "nome")?)?, s(a, "formula")?.trim()); let ant = if txt(a, "nome_antigo").is_empty() { n } else { txt(a, "nome_antigo") };
    Loja::new(c).editar(rel(a)?, |d| {
        let i = lista(d, "tabelas").iter().position(|x| igual(txt(x, "nome"), ant)); if (i.is_none() || !igual(n, ant)) && nome_livre(d, n) != n { bail!("já existe '{n}'") }
        if i.is_some() && n != ant { renomeia_tabela(d, ant, n) } let v = arr(d, "tabelas"); let mut x = i.map_or(json!({}), |i| v[i].clone()); x["nome"] = json!(n); x["formula"] = json!(f); if let Some(o) = x.as_object_mut() { o.remove("parametro"); } match i { Some(i) => v[i] = x, None => v.push(x) }
        let m = modelo::carregar(d, &c.dir)?; erro_de(&m, &format!("tabela {n}"))?; let t = &m.tabs[m.tab(n).ok_or_else(|| anyhow!("tabela não criada"))?]; Ok(json!({"nome": n, "linhas": t.n, "colunas": t.cols.iter().filter(|c| c.auto_de.is_none()).map(|c| c.nome.clone()).collect::<Vec<_>>()}))
    })
}
fn campo_config(c: &Ctx, a: &Value) -> Result<Value> {
    let t = s(a, "tabela")?;
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let ti = m.tab(t).ok_or_else(|| anyhow!("tabela não encontrada: {t}"))?; let t = m.tabs[ti].nome.clone();
        let Some(col) = a["coluna"].as_str() else { if let Some(k) = a["tabela_de_datas"].as_str().filter(|k| !k.is_empty()) { let (_, ci) = m.campo(&t, k)?; let col = &m.tabs[ti].cols[ci]; let n = m.tabs[ti].n; if !col.e_data() { bail!("a coluna {k} não é de data") } if col.cod[..n].contains(&0) { bail!("a coluna {k} tem data em branco") } if col.dict.len() - 1 != n { bail!("a coluna {k} tem datas repetidas") } let mut v: Vec<f64> = col.dict.iter().skip(1).filter_map(V::num).collect(); if v.iter().any(|x| x.fract() != 0.0) { bail!("a coluna {k} tem horário junto da data") } v.sort_by(f64::total_cmp); if v.windows(2).any(|w| w[1] - w[0] != 1.0) { bail!("a coluna {k} pula dias; a tabela de datas precisa ser contínua") } }
            for k in ["oculta", "x", "y", "tabela_de_datas", "descricao", "sinonimos"] { if !a[k].is_null() { d["config_tabelas"][&t][k] = a[k].clone() } } return Ok(json!({"ok": true})) };
        let (_, ci) = m.campo(&t, col)?; let col = m.tabs[ti].cols[ci].nome.clone();
        if let Some(o) = a["ordenar_por"].as_str().filter(|o| !o.is_empty()) { let (_, o) = m.campo(&t, o)?; let tab = &m.tabs[ti]; let mut h = std::collections::HashMap::new(); for l in 0..tab.n { if *h.entry(tab.cols[ci].cod[l]).or_insert(tab.cols[o].cod[l]) != tab.cols[o].cod[l] { bail!("'{}' tem mais de um valor para o mesmo '{col}'; não dá para ordenar por ela", tab.cols[o].nome) } } }
        for k in ["formato", "oculta", "ordenar_por", "agregacao", "descricao", "pasta", "categoria", "sinonimos"] { if !a[k].is_null() { d["config"][&t][&col][k] = a[k].clone() } } Ok(json!({"ok": true}))
    })
}
fn relacao_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let g = |k: &str| -> Result<(String, String)> { let (t, x) = m.campo(txt(&a[k], "tabela"), txt(&a[k], "coluna"))?; Ok((m.tabs[t].nome.clone(), m.tabs[t].cols[x].nome.clone())) }; let (mut de, mut pa) = (g("de")?, g("para")?); if de.0 == pa.0 { bail!("escolha duas tabelas diferentes") }
        let un = |x: &(String, String)| m.campo(&x.0, &x.1).map(|(t, k)| m.tabs[t].cols[k].post().iter().skip(1).all(|p| p.len() < 2)).unwrap_or(false); let (ud, up) = (un(&de), un(&pa));
        let card = match txt(a, "cardinalidade") { "" => if up { "*:1" } else if ud { std::mem::swap(&mut de, &mut pa); "*:1" } else { "*:*" }, x @ ("*:1" | "1:1" | "*:*") => x, "1:*" => { std::mem::swap(&mut de, &mut pa); "*:1" } x => bail!("cardinalidade desconhecida: {x}") };
        let id = if txt(a, "id").is_empty() { novo_id("r") } else { txt(a, "id").to_owned() }; let v = arr(d, "relacoes"); let outra = v.iter().any(|r| r["id"] != json!(id) && r["ativa"] != json!(false) && { let p = [txt(&r["de"], "tabela"), txt(&r["para"], "tabela")]; p.contains(&&*de.0) && p.contains(&&*pa.0) });
        if a["ativa"].as_bool() == Some(true) && outra { bail!("já existe uma relação ativa entre {} e {}; desative-a primeiro", de.0, pa.0) }
        let x = json!({"id": id, "de": {"tabela": de.0, "coluna": de.1}, "para": {"tabela": pa.0, "coluna": pa.1}, "cardinalidade": card, "direcao": if txt(a, "direcao") == "ambas" { "ambas" } else { "unica" }, "seguranca": a["seguranca"] == true, "ativa": a["ativa"].as_bool().unwrap_or(!outra)});
        match v.iter().position(|r| r["id"] == json!(id)) { Some(i) => v[i] = x.clone(), None => v.push(x.clone()) }
        let m = modelo::carregar(d, &c.dir)?; if !m.rels.iter().any(|r| r.id == id) { bail!("{}", m.erros.iter().map(|e| txt(e, "erro")).collect::<Vec<_>>().join("; ")) }
        // dois caminhos de mesma força entre as mesmas tabelas: o filtro não saberia por onde ir
        if x["ativa"] == json!(true) { if let Some((o, t)) = m.rels.iter().position(|r| r.id == id).and_then(|i| dax::caminhos::empate(&m, i)) {
            if a["ativa"].as_bool() == Some(true) { bail!("ativar esta relação cria dois caminhos iguais de {o} até {t}; desative uma das outras ou deixe esta inativa") }
            let v = arr(d, "relacoes"); if let Some(y) = v.iter_mut().find(|r| r["id"] == json!(id)) { y["ativa"] = json!(false); return Ok(y.clone()) }
        } }
        Ok(x)
    })
}
fn relacao_excluir(c: &Ctx, a: &Value) -> Result<Value> { let id = s(a, "id")?; Loja::new(c).editar(rel(a)?, |d| { let v = arr(d, "relacoes"); let n = v.len(); v.retain(|r| r["id"] != json!(id)); if v.len() == n { bail!("relação não encontrada") } Ok(json!({"ok": true})) }) }
/// Relação candidata: mesmo nome (ou "id" + tabela), tipos iguais, valores únicos de um lado e boa cobertura do outro.
fn detecta(d: &mut Value, c: &Ctx, so: Option<&[String]>) -> Result<usize> {
    let m = modelo::carregar(d, &c.dir)?; let mut n = 0; let nz = |s: &str| s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    for (i, x) in m.tabs.iter().enumerate() { for (j, y) in m.tabs.iter().enumerate() {
        if i == j || lista(d, "relacoes").iter().any(|r| { let p = [txt(&r["de"], "tabela"), txt(&r["para"], "tabela")]; p.contains(&&*x.nome) && p.contains(&&*y.nome) }) { continue } if so.is_some_and(|s| !s.contains(&x.nome) && !s.contains(&y.nome)) { continue }
        'c: for a in x.cols.iter().filter(|c| c.auto_de.is_none()) { for b in y.cols.iter().filter(|c| c.auto_de.is_none()) {
            let (na, nb) = (nz(&a.nome), nz(&b.nome)); let sing = nz(&y.nome).trim_end_matches('s').to_owned(); let geral = ["id", "codigo", "código", "cod", "nome", "descricao", "descrição", "tipo", "status", "data"].contains(&&*na); let casa = na == nb && !geral || ["id", "codigo", "código", "cod"].contains(&&*nb) && (na == format!("id{sing}") || na == format!("{sing}id") || na == sing || na == format!("cod{sing}"));
            if !casa || a.tipo != b.tipo || matches!(&*a.tipo, "decimal" | "moeda" | "logico") || b.dict.len() < 3 || b.post().iter().skip(1).any(|p| p.len() > 1) || b.cod[..y.n].contains(&0) || a.post().iter().skip(1).all(|p| p.len() < 2) && x.n <= y.n && na == nb && i > j { continue }
            let hb: std::collections::HashSet<&V> = b.dict.iter().skip(1).collect(); let ok = a.dict.iter().skip(1).filter(|v| hb.contains(v)).count(); if a.dict.len() < 2 || ok * 2 < a.dict.len() - 1 { continue }
            arr(d, "relacoes").push(json!({"id": novo_id("r"), "de": {"tabela": x.nome, "coluna": a.nome}, "para": {"tabela": y.nome, "coluna": b.nome}, "cardinalidade": "*:1", "direcao": "unica", "ativa": true})); n += 1;
            if let Ok(m) = modelo::carregar(d, &c.dir) { if m.rels.last().is_some_and(|_| dax::caminhos::empate(&m, m.rels.len() - 1).is_some()) { if let Some(y) = arr(d, "relacoes").last_mut() { y["ativa"] = json!(false) } } } break 'c
        } }
    } }
    Ok(n)
}
fn detectar_relacoes(c: &Ctx, a: &Value) -> Result<Value> { Loja::new(c).editar(rel(a)?, |d| Ok(json!({"criadas": detecta(d, c, None)?}))) }
fn avaliar_dax(c: &Ctx, a: &Value) -> Result<Value> {
    let (_, m) = com_modelo(c, a)?; let q = s(a, "consulta")?; dax::registro(); let t0 = std::time::Instant::now();
    // "posição N" vira também linha e coluna, para a tela apontar o lugar
    let r = dax::consultar_todos(&m, q).map_err(|e| { let m = format!("{e:#}"); match m.split("posição ").nth(1).and_then(|x| x.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<usize>().ok()) { Some(p) => { let ant: String = q.chars().take(p.saturating_sub(1)).collect(); anyhow!("{m} (linha {}, coluna {})", ant.matches('\n').count() + 1, ant.chars().rev().take_while(|c| *c != '\n').count() + 1) } None => anyhow!("{m}") } })?;
    let mut v: Vec<Value> = r.iter().map(|t| t.json(0, 1000)).collect(); let mut r = v[0].clone(); if v.len() > 1 { r["resultados"] = json!(std::mem::take(&mut v)) } r["ms"] = json!(t0.elapsed().as_millis() as u64);
    let l = dax::registro(); if !l.is_empty() { r["registro"] = json!(l) } Ok(r)
}
fn funcoes(_: &Ctx, _: &Value) -> Result<Value> { let mut l: Vec<Value> = dax::FUNCOES.iter().map(|(c, f)| json!({"categoria": c, "funcoes": f.split(' ').collect::<Vec<_>>()})).collect(); l.push(json!({"categoria": "Metadados do modelo", "funcoes": dax::info::nomes().collect::<Vec<_>>()})); Ok(json!(l)) }

// ---------- páginas e visuais ----------
fn pag<'a>(d: &'a mut Value, id: &str) -> Result<&'a mut Value> { d["paginas"].as_array_mut().into_iter().flatten().find(|p| txt(p, "id") == id).ok_or_else(|| anyhow!("página não encontrada: {id}")) }
fn pag_ref<'a>(d: &'a Value, id: &str) -> Result<&'a Value> { lista(d, "paginas").iter().find(|p| txt(p, "id") == id || txt(p, "nome") == id).ok_or_else(|| anyhow!("página não encontrada: {id}")) }
fn mescla(v: &mut Value, n: &Value) { for (k, x) in n.as_object().into_iter().flatten() { if k == "id" { continue } if x.is_null() { if let Some(m) = v.as_object_mut() { m.shift_remove(k); } } else { v[k] = x.clone() } } }
fn pagina_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let p = &a["pagina"]; if !p.is_object() { bail!("'pagina' é um objeto") }
    Loja::new(c).editar(rel(a)?, |d| {
        let id = txt(p, "id").to_owned(); let id = if id.is_empty() { let mut n = pagina_nova(&format!("Página {}", lista(d, "paginas").len() + 1)); for k in ["largura", "altura"] { if d["tema"]["pagina"][k].is_number() { n[k] = d["tema"]["pagina"][k].clone() } } mescla(&mut n, p); let id = txt(&n, "id").to_owned(); arr(d, "paginas").push(n); id } else { let x = pag(d, &id)?; mescla(x, p); id };
        if let Some(k) = a["posicao"].as_u64() { let v = arr(d, "paginas"); let i = v.iter().position(|p| txt(p, "id") == id).unwrap_or(0); let x = v.remove(i); v.insert((k as usize).min(v.len()), x) } Ok(json!({"id": id}))
    })
}
fn pagina_duplicar(c: &Ctx, a: &Value) -> Result<Value> { let id = s(a, "id")?; Loja::new(c).editar(rel(a)?, |d| { let i = lista(d, "paginas").iter().position(|p| txt(p, "id") == id).ok_or_else(|| anyhow!("página não encontrada"))?; let mut p = d["paginas"][i].clone(); let n = novo_id("p"); p["id"] = json!(n); p["nome"] = json!(format!("{} (cópia)", txt(&p, "nome"))); arr(d, "paginas").insert(i + 1, p); Ok(json!({"id": n})) }) }
fn pagina_excluir(c: &Ctx, a: &Value) -> Result<Value> { let id = s(a, "id")?; Loja::new(c).editar(rel(a)?, |d| { let v = arr(d, "paginas"); if v.len() < 2 { bail!("o relatório precisa de pelo menos uma página") } let n = v.len(); v.retain(|p| txt(p, "id") != id); if v.len() == n { bail!("página não encontrada") } Ok(json!({"ok": true})) }) }
/// Só aceita imagem embutida de tipos conhecidos: o texto vai para dentro do SVG.
pub fn imagem_ok(i: &str) -> bool { i.strip_prefix("data:image/").is_some_and(|r| r.split_once(";base64,").is_some_and(|(t, b)| ["png", "jpeg", "gif", "webp"].contains(&t) && b.bytes().all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c)))) }
fn confere_visual(v: &Value, m: &Modelo) -> Result<()> {
    if !VISUAIS.contains(&txt(v, "tipo")) { bail!("tipo de visual desconhecido: '{}'. Use: {}", txt(v, "tipo"), VISUAIS.join(", ")) }
    for (k, l) in v["campos"].as_object().into_iter().flatten() { for f in l.as_array().ok_or_else(|| anyhow!("campos.{k} é uma lista"))? { if ["eixo", "legenda", "linhas", "colunas", "detalhes", "multiplos", "reproducao", "categorias", "tendencia", "tarefas", "explicar", "expandir", "caminho"].contains(&&**k) || txt(v, "tipo") == "segmentacao" && (k != "valores" || lista(&v["campos"], "eixo").is_empty()) { consulta::dim(m, f)?; } else { consulta::valor(m, f)?; } } }
    if !lista(v, "calculos").is_empty() && !["segmentacao", "texto", "forma", "imagem", "botao", "narrativa", "fluxo", "script", "metas", "perguntas", "indicador", "kpi"].contains(&txt(v, "tipo")) { let mut ns: Vec<String> = v["campos"].as_object().into_iter().flatten().flat_map(|x| x.1.as_array().into_iter().flatten()).map(|f| consulta::valor(m, f).map(|x| x.nome).or_else(|_| consulta::dim(m, f).map(|x| x.nome)).unwrap_or_default().to_lowercase()).collect(); for c in lista(v, "calculos") { let n = txt(c, "nome").trim(); if n.is_empty() || n.contains(['[', ']']) { bail!("o cálculo visual precisa de um nome sem colchetes") } if ns.contains(&n.to_lowercase()) { bail!("já existe '{n}' neste visual") } ns.push(n.to_lowercase()); visual::confere(txt(c, "formula")).map_err(|e| anyhow!("{n}: {e}"))? } }
    if v["formato"]["cor_regra"]["campo"].is_object() { consulta::valor(m, &v["formato"]["cor_regra"]["campo"]).map_err(|e| anyhow!("cor por regra: {e}"))?; }
    for x in lista(v, "valores") { consulta::valor(m, &x["campo"]).map_err(|e| anyhow!("valor do texto: {e}"))?; if x["eixo"].is_object() { consulta::dim(m, &x["eixo"])?; } }
    if v["resposta"].is_object() && txt(&v["resposta"], "tipo") != "perguntas" { confere_visual(&v["resposta"], m)? }
    for (k, f) in v["formato"]["fx"].as_object().into_iter().flatten() { consulta::valor(m, f).map_err(|e| anyhow!("fx de {k}: {e}"))?; }
    Ok(())
}
/// Primeiro espaço da página onde o visual novo cabe sem cobrir outro.
fn lugar_livre(p: &Value, w: f64, h: f64) -> (f64, f64) {
    let n = |v: &Value, k: &str, x: f64| v[k].as_f64().unwrap_or(x); let (lp, ap) = (n(p, "largura", 1280.0), n(p, "altura", 720.0)); let vs = lista(p, "visuais"); let mut y = 16.0;
    while y + h <= ap { let mut x = 16.0; while x + w <= lp { if !vs.iter().any(|q| x < n(q, "x", 0.0) + n(q, "w", 0.0) + 8.0 && x + w + 8.0 > n(q, "x", 0.0) && y < n(q, "y", 0.0) + n(q, "h", 0.0) + 8.0 && y + h + 8.0 > n(q, "y", 0.0)) { return (x, y) } x += 24.0 } y += 24.0 }
    let k = vs.len() as f64 * 20.0 % 200.0; (16.0 + k, 16.0 + k)
}
fn visual_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let vs = a["visuais"].as_array().ok_or_else(|| anyhow!("'visuais' é uma lista"))?;
    if a["leitor"] == true { let n = rel(a)?; let mut d = Loja::new(c).ler(n)?; filtro::aplica(c, n, &mut d); return filtro::leitor_visuais(c, a, &d) }
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let pid = txt(pag_ref(d, s(a, "pagina")?)?, "id").to_owned(); let pred: std::collections::HashMap<String, Value> = vs.iter().filter_map(|v| Some((txt(v, "tipo").to_owned(), json!(tema::predef_padrao(d, txt(v, "tipo"))?)))).collect(); let p = pag(d, &pid)?; let mut ids = vec![];
        for v in vs {
            let id = txt(v, "id"); let (px, py) = if id.is_empty() { lugar_livre(p, v["w"].as_f64().unwrap_or(400.0), v["h"].as_f64().unwrap_or(280.0)) } else { (0.0, 0.0) }; let l = arr(p, "visuais");
            let i = if id.is_empty() { l.push(json!({"predef": pred.get(txt(v, "tipo")).cloned().unwrap_or(Value::Null), "id": novo_id("v"), "tipo": "colunas", "x": px, "y": py, "w": 400, "h": 280, "campos": {}, "filtros": [], "formato": {}})); l.len() - 1 } else { l.iter().position(|x| txt(x, "id") == id).ok_or_else(|| anyhow!("visual não encontrado: {id}"))? };
            mescla(&mut l[i], v); for k in ["w", "h"] { if l[i][k].as_f64().unwrap_or(0.0) < 10.0 { l[i][k] = json!(10) } }
            if id.is_empty() || !v["campos"].is_null() || !v["tipo"].is_null() || v["valores"].is_array() || v["resposta"].is_object() || v["formato"]["fx"].is_object() { confere_visual(&l[i], &m)? } ids.push(l[i]["id"].clone());
        }
        for (i, v) in ids.iter().zip(vs) { for (g, o, x) in filtro::do_grupo(d, i.as_str().unwrap_or(""), v) { if let Some(k) = arr(pag(d, &g)?, "visuais").iter_mut().find(|k| txt(k, "id") == o) { mescla(k, &x) } } }
        Ok(json!({"ids": ids}))
    })
}
fn visual_excluir(c: &Ctx, a: &Value) -> Result<Value> { let ids = lista(a, "ids"); Loja::new(c).editar(rel(a)?, |d| { let v = arr(pag(d, s(a, "pagina")?)?, "visuais"); let n = v.len(); v.retain(|x| !ids.contains(&x["id"])); Ok(json!({"excluidos": n - v.len()})) }) }
fn filtros_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let f = a["filtros"].as_array().ok_or_else(|| anyhow!("'filtros' é uma lista"))?;
    if a["leitor"] == true { let n = rel(a)?; let mut d = Loja::new(c).ler(n)?; filtro::aplica(c, n, &mut d); return filtro::leitor_filtros(c, a, &d) }
    Loja::new(c).editar(rel(a)?, |d| { let m = modelo::carregar(d, &c.dir)?; let ev = dax::Ev::new(&m); consulta::contexto(&ev, &Default::default(), &[f])?; match a["pagina"].as_str().filter(|x| !x.is_empty()) { Some(p) => pag(d, p)?["filtros"] = json!(f), None => d["filtros"] = json!(f) } Ok(json!({"ok": true})) })
}

// ---------- cálculo e desenho ----------
/// Filtros que chegam de fora do visual: relatório, página e segmentações.
fn filtros_de(d: &Value, p: &Value, id: &str) -> Vec<Value> {
    let mut f: Vec<Value> = lista(d, "filtros").iter().chain(lista(p, "filtros")).cloned().collect();
    for q in lista(d, "paginas") { for v in lista(q, "visuais") { if txt(v, "tipo") != "segmentacao" || txt(v, "id") == id || !v["filtro"].is_object() { continue } let aqui = q["id"] == p["id"]; if !(aqui && txt(&p["interacoes"][txt(v, "id")], id) != "nenhum" || !aqui && lista(v, "paginas").contains(&p["id"])) { continue } f.push(v["filtro"].clone()) } }
    f
}
struct Desenho { svg: String, w: f64, h: f64, dados: Value }
#[allow(clippy::too_many_arguments)]
fn calcular(d: &Value, m: &Modelo, v: &Value, fora: &[Value], sel: &[Value], a: &Value, w: f64, h: f64, rola: bool) -> Result<Desenho> {
    let ev = dax::Ev::new(m); let sp = consulta::sem_parametros(&ev, v, &[fora, sel])?; let v = sp.as_ref().unwrap_or(v); let t = grafico::Tema::de(&d["tema"]); let mut ev = ev; ev.tema = Some(grafico::Tema::de(&d["tema"])); let ev = ev; let cfx = condicao::com_fx(&ev, v, &[fora, sel], &t)?; let v = &*cfx; let f = &v["formato"]; let tipo = txt(v, "tipo"); let vazio: Vec<Value> = vec![];
    let p = Pedido { visual: v, fora: vec![fora, sel], destacar: a["destacar"].as_array().unwrap_or(&vazio), nivel: a["nivel"].as_u64().unwrap_or(0) as usize, expandir: a["expandir"].as_bool().unwrap_or(false), caminho: a["caminho_detalhe"].as_array().unwrap_or(&vazio) };
    let c = &v["campos"]; 
    Ok(match tipo {
        "tabela" => { let r = grade::tabela(&ev, &p, a["limite"].as_u64().unwrap_or(1000).clamp(1, 30_000) as usize)?; let svg = if a["sem_svg"] == true { String::new() } else { grade::desenha(&r["grade"], w, h, &t) }; Desenho { svg, w, h, dados: r } }
        "matriz" => { let ab = a["abertas"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect::<std::collections::HashSet<_>>()); let r = grade::matriz(&ev, &p, ab.as_ref())?; let svg = if a["sem_svg"] == true { String::new() } else { grade::desenha(&r["grade"], w, h, &t) }; Desenho { svg, w, h, dados: r } }
        "cartao" | "cartao_classico" => { let (svg, w, h, dados) = cartao::cartao(&ev, &p, w, h, rola, &t)?; Desenho { svg, w, h, dados } }
        "mapa" | "mapa_formas" => { let (svg, w, h, dados) = mapa::mapa(&ev, d, &p, a, w, h, &t)?; Desenho { svg, w, h, dados } }
        "gantt" => { let (svg, w, h, dados) = gantt::gantt(&ev, &p, a, w, h, rola, &t)?; Desenho { svg, w, h, dados } }
        "arvore" => { let (svg, w, h, dados) = arvore::arvore(&ev, &p, a, w, h, rola, &t)?; Desenho { svg, w, h, dados } }
        "influenciadores" => { let (svg, w, h, dados) = influencia::influencia(&ev, &p, a, w, h, &t)?; Desenho { svg, w, h, dados } }
        "cartao_linhas" => { let (svg, w, h, dados) = cartao::linhas(&ev, &p, w, h, rola, &t)?; Desenho { svg, w, h, dados } }
        "indicador" | "kpi" => {
            let r = consulta::cartao(&ev, &p)?; let g = |k: &str| r.iter().find(|x| x.0.starts_with(k)).and_then(|x| x.1.num()); let x = r.iter().find(|x| !["meta:", "minimo:", "maximo:"].iter().any(|k| x.0.starts_with(k))).ok_or_else(|| anyhow!("adicione um campo em Valores"))?; let fm = consulta::valor(m, &c["valores"][0])?.fmt; let val = x.1.num(); let meta = g("meta:").or(f["meta"].as_f64()); let mut dd = json!({"cartoes": [{"nome": x.0, "valor": x.1.js(), "texto": x.2}], "meta": meta});
            let svg = if tipo == "indicador" { let mi = g("minimo:").or(f["minimo"].as_f64()).unwrap_or(0.0); let ma = g("maximo:").or(f["maximo"].as_f64()).unwrap_or_else(|| val.unwrap_or(1.0).max(meta.unwrap_or(0.0)) * if meta.is_some() { 1.25 } else { 2.0 }); dd["maximo"] = json!(ma); formas::indicador(val, mi, ma, meta, &fm, w, h, &t, f) } else {
                let mut se = vec![]; let mut dt = String::new(); if !lista(c, "eixo").is_empty() { let g = consulta::grafico(&ev, &Pedido { visual: &json!({"tipo": "linha", "campos": {"eixo": c["eixo"], "valores": [c["valores"][0]]}, "filtros": v["filtros"]}), fora: p.fora.clone(), destacar: &[], nivel: 0, expandir: true, caminho: &[] })?; se = g.series[0].val.clone(); dt = g.cats.last().cloned().unwrap_or_default() } dd["data"] = json!(dt); dd["tendencia"] = json!(se); formas::kpi(&x.0, val, meta, &fm, &se, &dt, w, h, &t, f) };
            Desenho { svg, w, h, dados: dd }
        }
        "segmentacao" => segmentacao(&ev, v, &[fora, sel], a, w, h, &t)?,
        "nav_paginas" | "nav_marcadores" => { let mut v = v.clone(); if a["marcador"].is_string() { v["nav_atual"] = a["marcador"].clone() } let (svg, dados) = navega::navegador(d, &v, txt(a, "pagina"), w, h, &t); Desenho { svg, w, h, dados } }
        "texto" | "narrativa" => { let (svg, h, dados) = texto::caixa(&ev, v, &p.fora, w, h, rola, &t); Desenho { svg, w, h, dados } }
        "botao" | "forma" | "fluxo" => Desenho { svg: texto::elemento(&ev, v, &p.fora, "", w, h, &t), w, h, dados: json!({"estados": if rola { texto::estados(&ev, v, &p.fora, w, h, &t) } else { json!({}) }, "dica": txt(f, "dica_texto")}) },
        "script" => { let (svg, dados) = script::visual(&ev, &p, w, h, &t)?; Desenho { svg, w, h, dados } }
        "perguntas" => if v["resposta"]["campos"].is_object() { let mut r = v["resposta"].clone(); r["id"] = v["id"].clone(); if txt(&r, "tipo") == "perguntas" { bail!("resposta inválida") } calcular(d, m, &r, fora, sel, a, w, h, rola)? } else { Desenho { svg: String::new(), w, h, dados: json!({"sugestoes": if lista(f, "sugestoes").is_empty() { sugestoes(m) } else { f["sugestoes"].clone() }}) } },
        "metas" => { let cx = Ctx { dir: imagens::dir(), headless: true }; let (svg, dados) = metas::desenho(&cx, f, w, h, &t)?; Desenho { svg, w, h, dados } }
        "imagem" => Desenho { svg: imagens::visual(v, w, h), w, h, dados: json!({}) },
        _ => { let mut f = std::borrow::Cow::Borrowed(f);
            if let Some(k) = lista(c, "multiplos").first() { return multiplos(&ev, &p, k, f.as_ref(), a, (w, h), rola, &t) }
            let mut qf = vec![]; let mut qd = None; if let Some(k) = lista(c, "reproducao").first().filter(|_| tipo == "dispersao") {
                // eixo de reprodução: a escala sai do conjunto inteiro e o quadro escolhido vira filtro
                let mut v2 = v.clone(); let mut e = lista(c, "eixo").to_vec(); e.push(k.clone()); let ne = e.len() - 1; v2["campos"]["eixo"] = json!(e); v2["formato"]["max_pontos"] = json!(30000); let tudo = consulta::grafico(&ev, &Pedido { visual: &v2, fora: p.fora.clone(), destacar: &[], nivel: ne, expandir: true, caminho: p.caminho })?; let fs = [&p.fora[..], &[lista(v, "filtros")]].concat(); let it = consulta::itens(&ev, k, &fs, "", 2000)?; let l = lista(&it, "itens").to_vec(); let i = a["quadro"].as_u64().map_or(l.len().saturating_sub(1), |x| (x as usize).min(l.len().saturating_sub(1)));
                if let Some(x) = l.get(i) { qf.push(json!({"tabela": k["tabela"], "coluna": k["coluna"], "op": "em", "valor": [x[0]]})); let ex = |j: usize| tudo.series.get(j).map(|s| s.val.iter().flatten().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)))).filter(|x| x.0 <= x.1).unwrap_or((0.0, 1.0)); let cat = f["x_categoria"] == true; let (xx, yy, zz) = if cat { ((0.0, 1.0), ex(0), ex(1)) } else { (ex(0), ex(1), ex(2)) }; qd = Some(([xx.0, xx.1, yy.0, yy.1, zz.1], x[1].as_str().unwrap_or("").to_owned(), l.iter().map(|x| x[1].clone()).collect::<Vec<_>>())) }
            }
            let mut p2 = p; if !qf.is_empty() { p2.fora.push(&qf) } let mut x = consulta::grafico(&ev, &p2)?; if let Some((e, q, l)) = qd { x.escala = Some(e); x.quadro = Some(q); x.quadros = l }
            let z = |k: &str| Some((a["zoom"][k][0].as_f64()?, a["zoom"][k][1].as_f64()?)); if let Some((p, q)) = z("x") { x.janela(p, q) } if z("y").is_some() { f.to_mut()["_zoom_y"] = a["zoom"]["y"].clone() }
            // visual pequeno: sai primeiro a legenda, depois os títulos e os eixos
            if f["responsivo"] != false && (w < 200.0 || h < 130.0) { let g = f.to_mut(); if !g.is_object() { *g = json!({}) } g["legenda"] = json!("nao"); for k in ["titulo_x", "titulo_y", "titulo_y2"] { g[k] = json!("") } if h < 90.0 { g["eixo_x"] = json!(false) } if w < 120.0 { g["eixo_y"] = json!(false) } }
            let f = &*f; let (w2, h2) = if rola { grafico::tamanho(tipo, &x, w, h) } else { (w, h) }; Desenho { svg: grafico::desenhar(tipo, &x, f, w2, h2, &t), w: w2, h: h2, dados: x.json() } }
    })
}
/// Segmentação: os itens (ou a hierarquia) para a tela e um desenho simples para a exportação.
fn segmentacao(ev: &dax::Ev, v: &Value, fora: &[&[Value]], a: &Value, w: f64, h: f64, t: &grafico::Tema) -> Result<Desenho> {
    let (c, f) = (&v["campos"], &v["formato"]); let est = txt(f, "estilo"); let mut o = grafico::Out { s: String::new() }; let eixo = lista(c, "eixo");
    let caixa = |o: &mut grafico::Out, x: &str| { o.r(0.5, 0.5, w - 1.0, 28.0, &t.fundo, &format!(r#"stroke="{}" rx="4""#, t.sub)); o.t(8.0, 19.0, &grafico::corta(x, 12.0, w - 16.0), 12.0, &t.texto, "start", "") };
    let Some(k) = eixo.first().or(lista(c, "valores").first()) else { if est == "entrada" { caixa(&mut o, txt(v, "texto_entrada")); return Ok(Desenho { svg: o.s, w, h, dados: json!({"itens": [], "tipo": "texto"}) }) } bail!("adicione um campo") };
    let hier = eixo.len() > 1 && f["valores_campo"] != true; let mut r = if hier { filtro::hierarquia(ev, eixo, fora, txt(a, "busca"))? } else { consulta::itens(ev, k, fora, txt(a, "busca"), 1000)? };
    if !hier && !eixo.is_empty() { if let Some(x) = lista(c, "valores").first() {
        let (d, q) = (consulta::dim(ev.m, k)?, consulta::valor(ev.m, x)?); let (cx, _) = consulta::contexto(ev, &Default::default(), fora)?;
        r["medidas"] = json!(consulta::agrupar(ev, &cx, &[d.clone()], &[q.clone()], &[], &json!({}), 1000)?.iter().map(|l| json!([ev.dv(&d, l.k[0]).js(), consulta::texto_din(&q, &l.v[0], &l.f[0])])).collect::<Vec<_>>())
    } }
    let ff = &v["filtro"]; let on = |x: &Value| lista(ff, "valor").contains(x) || lista(ff, "valores").iter().any(|l| l[0] == *x);
    if est == "intervalo" && ff["op"] != "entre" { let g = |x: &Value| tb::de_js(x, true).txt(); o.t(4.0, 18.0, &format!("{} a {}", g(&r["minimo"]), g(&r["maximo"])), 12.0, &t.texto, "start", "") }
    else if ["intervalo", "antes", "depois", "relativa", "hora", "data", "entrada", "suspensa"].contains(&est) { caixa(&mut o, &filtro::resumo(ff)) }
    else if est == "botoes" || est == "blocos" {
        let it = lista(&r, "itens"); let n = it.len(); let cols = match txt(f, "seg_layout") { "vertical" => 1, "horizontal" => n.max(1), _ => f["seg_colunas"].as_u64().map_or(((w / 130.0).round() as usize).max(1), |x| x.clamp(1, 50) as usize) }; let e = f["seg_espaco"].as_f64().unwrap_or(6.0).clamp(0.0, 60.0); let com = r["medidas"].is_array(); let (bw, bh) = ((w - e * (cols - 1) as f64) / cols as f64, if com { 46.0 } else { 30.0 });
        for (i, x) in it.iter().enumerate() { let (px, py) = ((i % cols) as f64 * (bw + e), (i / cols) as f64 * (bh + e)); if py + bh > h { break } let l = on(&x[0]); let (fu, tx) = if l { (t.cores[0].as_str(), "#ffffff") } else { (t.fundo.as_str(), t.texto.as_str()) };
            o.r(px + 0.5, py + 0.5, (bw - 1.0).max(4.0), bh - 1.0, fu, &format!(r#"stroke="{}" rx="4""#, t.sub)); o.t(px + bw / 2.0, py + 19.0, &grafico::corta(x[1].as_str().unwrap_or(""), 12.0, bw - 10.0), 12.0, tx, "middle", "");
            if let Some(m) = lista(&r, "medidas").iter().find(|m| m[0] == x[0]) { o.t(px + bw / 2.0, py + 36.0, &grafico::corta(m[1].as_str().unwrap_or(""), 11.0, bw - 10.0), 11.0, tx, "middle", r#"font-weight="600""#) } }
    } else {
        for (i, x) in lista(&r, "itens").iter().enumerate().take((h / 22.0) as usize) { let y = i as f64 * 22.0; o.r(4.0, y + 5.0, 12.0, 12.0, if on(&x[0]) { &t.cores[0] } else { &t.fundo }, &format!(r#"stroke="{}" rx="2""#, t.sub)); if let Some(u) = x[2].as_str() { o.s += &imagens::desenha(u, imagens::Caixa { x: 24.0, y: y + 1.0, w: 20.0, h: 20.0 }, "", "") } else { o.t(24.0, y + 15.0, &grafico::corta(x[1].as_str().unwrap_or(""), 12.0, w - 30.0), 12.0, &t.texto, "start", "") } }
    }
    Ok(Desenho { svg: o.s, w, h, dados: r })
}
/// Múltiplos pequenos: o mesmo gráfico repetido por item, em grade, com legenda e escala em comum.
#[allow(clippy::too_many_arguments)]
fn multiplos(ev: &dax::Ev, p: &Pedido, k: &Value, f: &Value, a: &Value, (w, h): (f64, f64), rola: bool, t: &grafico::Tema) -> Result<Desenho> {
    let v = p.visual; let tipo = txt(v, "tipo"); let fs = [&p.fora[..], &[lista(v, "filtros"), p.caminho]].concat(); let it = consulta::itens(ev, k, &fs, "", 100)?; let mut ps = vec![];
    for x in lista(&it, "itens") { let q = vec![json!({"tabela": k["tabela"], "coluna": k["coluna"], "op": "em", "valor": [x[0]]})]; let mut p2 = Pedido { visual: v, fora: p.fora.clone(), destacar: p.destacar, nivel: p.nivel, expandir: p.expandir, caminho: p.caminho }; p2.fora.push(&q); let d = consulta::grafico(ev, &p2)?; if d.series.iter().any(|s| s.val.iter().any(Option::is_some)) { ps.push((x[1].as_str().unwrap_or("").to_owned(), x[0].clone(), d)) } }
    let n = ps.len(); let cols = f["mult_colunas"].as_u64().map_or(((w / 210.0) as usize).clamp(1, 3).min(n.max(1)), |x| x.clamp(1, 6) as usize); let lins = f["mult_linhas"].as_u64().map_or(((h / 150.0) as usize).clamp(1, 3).min(n.div_ceil(cols).max(1)), |x| x.clamp(1, 6) as usize);
    let emp = tipo.ends_with("empilhada") || tipo.ends_with("empilhadas") || tipo == "combo_empilhado"; let (mut lo, mut hi) = (f64::MAX, f64::MIN); for (_, _, d) in &ps { for i in 0..d.cats.len() { let (mut m, mut q) = (0.0, 0.0); for s in &d.series { if let Some(x) = s.val[i] { if emp && !s.linha { if x >= 0.0 { q += x } else { m += x } } else { lo = lo.min(x); hi = hi.max(x) } } } if emp { lo = lo.min(m); hi = hi.max(q) } } }
    let mut g = grafico::G { o: grafico::Out { s: String::new() }, f, t, d: &consulta::Dados::default() }; let mut leg: Vec<(String, String, bool)> = vec![]; for (_, _, d) in &ps { let g2 = grafico::G { o: grafico::Out { s: String::new() }, f, t, d }; if d.series.len() > 1 { for l in g2.series_leg() { if !leg.iter().any(|x| x.0 == l.0) { leg.push(l) } } } } let (x0, y0, w1, h1) = g.legenda(&leg, w, h);
    let px = f["mult_tamanho"].as_f64().unwrap_or(12.0).clamp(6.0, 40.0); let tit = f["mult_titulo"] != false; let baixo = txt(f, "mult_pos") == "baixo"; let ht = if tit { px + 8.0 } else { 0.0 }; let esp = f["mult_espaco"].as_f64().unwrap_or(8.0).clamp(0.0, 60.0); let (cw, ch) = (w1 / cols as f64, h1 / lins as f64); let tl = n.div_ceil(cols); let cabe = if rola { n } else { (cols * lins).min(n) };
    let mut f2 = f.clone(); if !f2.is_object() { f2 = json!({}) } f2["legenda"] = json!("nao"); if f["mult_escala"] != "propria" && lo <= hi && !tipo.ends_with("_100") && tipo != "faixas" { f2["_faixa_y"] = json!([lo, hi]) } if a["zoom"]["y"].is_array() { f2["_zoom_y"] = a["zoom"]["y"].clone() }
    let cor = grafico::cor_ok(txt(f, "mult_cor")).unwrap_or(&t.texto).to_owned(); let mut js = vec![];
    for (i, (nome, ch_v, d)) in ps.iter_mut().enumerate() { if i < cabe {
        let (x, y) = (x0 + (i % cols) as f64 * cw, y0 + (i / cols) as f64 * ch); let (iw, ih) = ((cw - esp).max(20.0), (ch - esp - ht).max(20.0)); if let (Some(p), Some(q)) = (a["zoom"]["x"][0].as_f64(), a["zoom"]["x"][1].as_f64()) { d.janela(p, q) }
        if tit { let (tx, an) = match txt(f, "mult_alinhar") { "centro" => (x + iw / 2.0, "middle"), "direita" => (x + iw, "end"), _ => (x + 2.0, "start") }; g.o.t(tx, if baixo { y + ih + px + 3.0 } else { y + px + 1.0 }, &grafico::corta(nome, px, iw), px, &cor, an, &format!(r#"class="mt" data-mult="{i}" font-weight="{}" {} {}"#, if f["mult_negrito"] == false { 400 } else { 600 }, if f["mult_italico"] == true { r#"font-style="italic""# } else { "" }, quadro::familia(txt(f, "mult_fonte")))) }
        g.o.s += &format!(r#"<g data-mult="{i}" transform="translate({x:.1} {:.1})">{}</g>"#, y + if baixo { 0.0 } else { ht }, grafico::desenhar(tipo, d, &f2, iw, ih, t)); if i % cols > 0 { g.o.l(x - esp / 2.0, y, x - esp / 2.0, y + ch - esp, &t.grade, "") } if i >= cols { g.o.l(x, y - esp / 2.0, x + iw, y - esp / 2.0, &t.grade, "") } }
        js.push(json!({"nome": nome, "chave": ch_v, "dados": d.json()})) }
    if n == 0 { g.o.t(w / 2.0, h / 2.0, "Sem dados para os filtros atuais", 12.0, &t.sub, "middle", "") }
    let svg = g.o.s; let mut dados = js.first().map_or_else(|| consulta::Dados::default().json(), |x| x["dados"].clone()); dados["multiplos"] = json!(js); dados["campo_multiplo"] = k.clone(); dados["grade"] = json!([lins, cols]); Ok(Desenho { svg, w, h: if rola { h.max(y0 + tl as f64 * ch) } else { h }, dados })
}
fn consultar_visual(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let vz = json!({}); let p = match a["pagina"].as_str() { Some(p) => pag_ref(&d, p)?, None => &vz };
    let v = if a["visual"].is_object() { let mut v = a["visual"].clone(); tema::veste_visual(&d["tema"], &mut v); v } else { let id = s(a, "id")?; lista(p, "visuais").iter().find(|v| txt(v, "id") == id).cloned().ok_or_else(|| anyhow!("visual não encontrado: {id}"))? };
    confere_visual(&v, &m)?; let f = filtros_de(&d, p, txt(&v, "id")); let (w, h) = (a["largura"].as_f64().or(v["w"].as_f64()).unwrap_or(480.0).clamp(20.0, 4000.0), a["altura"].as_f64().or(v["h"].as_f64()).unwrap_or(300.0).clamp(20.0, 4000.0));
    let r = celular::com_prazo(&d, || calcular(&d, &m, &v, &f, lista(a, "selecao"), a, w, h, true))?; celular::confere_linhas(&d, &r.dados)?; let mut o = json!({"tipo": v["tipo"], "dados": r.dados, "largura": r.w, "altura": r.h}); if v["formato"]["fx"].is_object() { let k = condicao::com_fx(&dax::Ev::new(&m), &v, &[&f, lista(a, "selecao")], &grafico::Tema::de(&d["tema"]))?; o["fx"] = k["_fx"].clone(); o["fx_erros"] = k["_fx_erros"].clone() } if let Some(x) = consulta::sem_parametros(&dax::Ev::new(&m), &v, &[&f[..], lista(a, "selecao")])? { o["titulo"] = json!(titulo(&x, &m)); o["campos"] = x["campos"].clone() }
    if a["sem_svg"] != true { let t = grafico::Tema::de(&d["tema"]); o["svg"] = json!(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{0}" height="{1}" viewBox="0 0 {0} {1}" font-family="{2}">{3}</svg>"#, r.w, r.h, t.fonte, r.svg)) } Ok(o)
}
fn valores_campo(c: &Ctx, a: &Value) -> Result<Value> {
    let (_, m) = com_modelo(c, a)?; let f = json!({"tabela": a["tabela"], "coluna": a["coluna"]}); let mut r = consulta::itens(&dax::Ev::new(&m), &f, &[], txt(a, "busca"), 500)?;
    if a["contar"] == true { let d = consulta::dim(&m, &f)?; let t = &m.tabs[d.c.0]; let k = &t.cols[d.c.1]; let mut n = vec![0u32; k.dict.len()]; for l in 0..t.n { n[k.cod[l] as usize] += 1 } r["contagem"] = json!(k.dict.iter().zip(&n).filter(|x| *x.1 > 0).map(|(v, n)| json!([v.js(), n])).collect::<Vec<_>>()) } Ok(r)
}
/// Imagem de um visual sozinho, com a moldura dele.
fn exportar_visual(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let (p, v) = acha_visual(&d, a)?; let mut v = v.clone(); let n = titulo(&v, &m); v["x"] = json!(0); v["y"] = json!(0); if let Some(o) = v.as_object_mut() { o.remove("oculto"); } let mut q = p.clone(); q["largura"] = json!(v["w"].as_f64().unwrap_or(400.0).max(100.0)); q["altura"] = json!(v["h"].as_f64().unwrap_or(300.0).max(100.0)); q["fundo"] = json!("#ffffff"); if let Some(o) = q.as_object_mut() { o.remove("tela"); o.remove("grupos"); } q["visuais"] = json!([v]);
    saida(a, &format!("{}.png", (if n.is_empty() { "Visual" } else { &n }).replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " ")), "image/png", &desenho::png(&pagina_svg_com(&d, &m, &q, lista(a, "selecao")), 2.0)?)
}
fn pagina_svg(d: &Value, m: &Modelo, p: &Value) -> String { pagina_svg_com(d, m, p, &[]) }
/// Retângulos atrás dos grupos com cor de fundo, contando os grupos de dentro.
fn fundos_grupo(p: &Value) -> String {
    let mut o = String::new(); let gs = &p["grupos"]; let n = |v: &Value, k: &str| v[k].as_f64().unwrap_or(0.0);
    for (k, g) in gs.as_object().into_iter().flatten() {
        let Some(cor) = grafico::cor_ok(txt(g, "fundo")) else { continue }; let dentro = |v: &Value| { let mut q = txt(v, "agrupado"); for _ in 0..20 { if q == k { return true } if q.is_empty() { break } q = txt(&gs[q], "dentro") } false };
        let l: Vec<&Value> = lista(p, "visuais").iter().filter(|v| v["oculto"] != true && dentro(v)).collect(); if l.is_empty() { continue }
        let (x0, y0) = l.iter().fold((f64::MAX, f64::MAX), |a, v| (a.0.min(n(v, "x")), a.1.min(n(v, "y")))); let (x1, y1) = l.iter().fold((f64::MIN, f64::MIN), |a, v| (a.0.max(n(v, "x") + n(v, "w")), a.1.max(n(v, "y") + n(v, "h"))));
        o += &format!(r#"<rect class="fundo-g" x="{}" y="{}" width="{}" height="{}" rx="4" fill="{cor}" fill-opacity="{:.2}"/>"#, x0 - 8.0, y0 - 8.0, x1 - x0 + 16.0, y1 - y0 + 16.0, 1.0 - n(g, "transp").clamp(0.0, 100.0) / 100.0);
    } o
}
/// Página inteira em SVG; `sel` são filtros que valem por cima dos da página.
fn pagina_svg_com(d: &Value, m: &Modelo, p: &Value, sel: &[Value]) -> String {
    let t = grafico::Tema::de(&d["tema"]); let (w, h) = (p["largura"].as_f64().unwrap_or(1280.0).clamp(100.0, 5000.0), p["altura"].as_f64().unwrap_or(720.0).clamp(100.0, 5000.0)); let mut o = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="{}"><rect width="{w}" height="{h}" fill="{}"/>"#, t.fonte, grafico::cor_ok(txt(p, "fundo")).unwrap_or("#ffffff")); let tela = &p["tela"]; let op = 1.0 - tela["transp"].as_f64().unwrap_or(0.0).clamp(0.0, 100.0) / 100.0; if op < 1.0 { o += &format!(r##"<rect width="{w}" height="{h}" fill="#ffffff" fill-opacity="{:.2}"/>"##, 1.0 - op) } if !txt(tela, "imagem").is_empty() { o += &imagens::desenha(txt(tela, "imagem"), imagens::Caixa { x: 0.0, y: 0.0, w, h }, match txt(tela, "encaixe") { "" => "centralizar", x => x }, &format!(r#"opacity="{op:.2}""#)) } o += &fundos_grupo(p);
    for v in lista(p, "visuais") {
        if v["oculto"] == true { continue } let g = |k: &str| v[k].as_f64().unwrap_or(0.0); let (x, y, w, h) = (g("x"), g("y"), g("w"), g("h")); let solto = ["texto", "forma", "imagem", "botao", "fluxo", "nav_paginas", "nav_marcadores"].contains(&txt(v, "tipo"));
        o += &format!(r#"<svg x="{x}" y="{y}" width="{w}" height="{h}">"#);
        let fs = filtros_de(d, p, txt(v, "id")); let cfx = condicao::com_fx(&dax::Ev::new(m), v, &[&fs, sel], &t); let v = cfx.as_deref().unwrap_or(v); let q = quadro::quadro(v, &titulo(v, m), solto, w, h, &t); o += &q.svg; let (iw, ih) = (q.w, q.h);
        match calcular(d, m, v, &fs, sel, &json!({"pagina": p["id"]}), iw, ih, false) { Ok(r) => o += &format!(r#"<svg x="{}" y="{}" width="{iw}" height="{ih}">{}</svg>"#, q.x, q.y, r.svg), Err(e) => { let mut z = grafico::Out { s: String::new() }; z.t(w / 2.0, h / 2.0, &grafico::corta(&e.to_string(), 11.0, w - 16.0), 11.0, &t.sub, "middle", ""); o += &z.s } }
        o += "</svg>";
    }
    o + "</svg>"
}
/// Título automático: "Valor por Categoria".
fn titulo(v: &Value, m: &Modelo) -> String {
    if !txt(v, "titulo").is_empty() { return txt(v, "titulo").into() } if ["cartao", "cartao_classico", "cartao_linhas", "gantt", "arvore", "influenciadores", "kpi", "tabela", "matriz", "narrativa", "texto", "botao", "forma", "fluxo", "script", "perguntas", "nav_paginas", "nav_marcadores"].contains(&txt(v, "tipo")) { return String::new() } let c = &v["campos"];
    let val: Vec<String> = if txt(v, "tipo") == "segmentacao" { vec![] } else { lista(c, "valores").iter().chain(lista(c, "linhas2")).filter_map(|f| consulta::valor(m, f).ok()).map(|v| v.nome).collect() }; let ds: Vec<String> = lista(c, "eixo").iter().take(1).chain(lista(c, "legenda")).filter_map(|f| consulta::dim(m, f).ok()).map(|d| d.nome).collect();
    match (val.is_empty(), ds.is_empty()) { (true, _) => ds.join(" e "), (_, true) => val.join(" e "), _ => format!("{} por {}", val.join(" e "), ds.join(" e ")) }
}
fn exportar(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let f = s(a, "formato")?; let n = rel(a)?;
    let ps: Vec<&Value> = match a["pagina"].as_str() { Some(p) => vec![pag_ref(&d, p)?], None if f == "pdf" || f == "html" => lista(&d, "paginas").iter().filter(|p| p["oculta"] != true).collect(), None => vec![d["paginas"].get(0).ok_or_else(|| anyhow!("sem páginas"))?] }; let svgs: Vec<String> = ps.iter().map(|p| pagina_svg(&d, &m, p)).collect();
    match f {
        "svg" => saida(a, &format!("{n}.svg"), "image/svg+xml", svgs[0].as_bytes()), "png" => saida(a, &format!("{n}.png"), "image/png", &desenho::png(&svgs[0], 2.0)?), "pdf" => saida(a, &format!("{n}.pdf"), "application/pdf", &desenho::pdf(&svgs)?),
        "html" => { let mut o = format!("<!doctype html><html lang=\"pt-BR\"><meta charset=\"utf-8\"><title>{0}</title><style>body{{font:16px Segoe UI,sans-serif;margin:24px;background:#f5f5f5;color:#191919}}section{{margin:0 0 32px}}svg{{max-width:100%;height:auto;box-shadow:0 1px 4px #0003}}</style><h1>{0}</h1>", grafico::esc(n)); for (p, s) in ps.iter().zip(&svgs) { o += &format!("<section><h2>{}</h2>{s}</section>", grafico::esc(txt(p, "nome"))) } saida(a, &format!("{n}.html"), "text/html", o.as_bytes()) }
        _ => bail!("formato desconhecido: {f}"),
    }
}
/// Dados de um visual em forma de tabela simples.
fn tab_visual(tipo: &str, d: &Value) -> Tab {
    let pj = |x: &Value| tb::de_js(x, true); let par = |l: &Value| -> Vec<V> { l.as_array().into_iter().flatten().map(|x| pj(&x[0])).collect() };
    match tipo {
        "gantt" => { let ns: Vec<String> = lista(d, "nomes").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); let nc = lista(d, "campos").len(); let mut t = Tab::new(ns[..nc].iter().cloned().chain(["Início".into(), "Fim".into(), "Progresso".into()]).collect()); t.rows = lista(d, "linhas").iter().filter(|l| l["nivel"].as_u64() == Some(nc as u64 - 1)).map(|l| lista(l, "chave").iter().chain([&l["inicio"], &l["fim"], &l["progresso"]]).map(pj).collect()).collect(); t }
        "arvore" => { let mut t = Tab::new(vec!["Nível".into(), "Valor".into(), txt(d, "nome").into()]); t.rows = lista(d, "niveis").iter().flat_map(|n| lista(n, "itens").iter().map(move |i| vec![pj(&n["nome"]), pj(&i["nome"]), pj(&i["valor"])])).collect(); t }
        "influenciadores" => { let mut t = Tab::new(vec!["Fator".into(), "Influência".into(), "Parte dos registros".into()]); t.rows = lista(d, "fatores").iter().map(|x| vec![pj(&x["frase"]), pj(&x["texto"]), pj(&x["parte"])]).collect(); t }
        "tabela" | "cartao_linhas" => { let mut t = Tab::new(lista(d, "colunas").iter().map(|c| txt(c, "nome").into()).collect()); t.rows = lista(d, "linhas").iter().map(par).collect(); t }
        "matriz" => { let nl = lista(d, "campos_linha").len(); let vs = lista(d, "valores"); let mut cs: Vec<String> = lista(d, "campos_linha").iter().map(|c| txt(c, "nome").into()).collect(); for k in lista(d, "colunas").iter().map(|c| lista(c, "rot").iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")).chain(["Total".into()]) { for v in vs { cs.push(format!("{k} {}", v.as_str().unwrap_or(""))) } } let mut t = Tab::new(cs); t.rows = lista(d, "linhas").iter().filter(|l| l["nivel"].as_u64() == Some(nl as u64 - 1)).map(|l| { let mut r: Vec<V> = lista(l, "chave").iter().map(pj).collect(); r.extend(par(&l["celulas"])); r }).collect(); t }
        "cartao" | "cartao_classico" if d["campo_categoria"].is_object() => { let mut t = Tab::new(std::iter::once(txt(d, "nome_categoria").to_owned()).chain(lista(d, "nomes").iter().filter_map(|x| x.as_str().map(str::to_owned))).collect()); t.rows = lista(d, "categorias").iter().map(|g| lista(g, "chave").iter().chain(lista(g, "valores")).map(pj).collect()).collect(); t }
        "cartao" | "cartao_classico" | "kpi" | "indicador" => { let k = lista(d, "cartoes"); let mut t = Tab::new(k.iter().map(|c| txt(c, "nome").into()).collect()); t.rows = vec![k.iter().map(|c| pj(&c["valor"])).collect()]; t }
        _ => { let se = lista(d, "series"); let mut cs: Vec<String> = lista(d, "campos").iter().map(|c| txt(c, "coluna").into()).collect(); cs.extend(se.iter().map(|s| txt(s, "nome").to_owned())); let mut t = Tab::new(cs); t.rows = lista(d, "chaves").iter().enumerate().map(|(i, k)| k.as_array().into_iter().flatten().map(pj).chain(se.iter().map(|s| pj(&s["valores"][i]))).collect()).collect(); t }
    }
}
/// CSV com ';' e BOM, que o Excel em português abre certo.
pub fn csv_de(t: &Tab) -> Result<Vec<u8>> { let mut w = csv::WriterBuilder::new().delimiter(b';').from_writer(vec![0xEF, 0xBB, 0xBF]); w.write_record(&t.cols)?; for r in &t.rows { w.write_record(r.iter().map(V::txt))? } Ok(w.into_inner().map_err(|e| anyhow!("{e}"))?) }
pub fn xlsx_de(t: &Tab, aba: &str) -> Result<Vec<u8>> {
    use rust_xlsxwriter::{Format, Workbook}; let mut wb = Workbook::new(); let sh = wb.add_worksheet(); let n: String = aba.chars().filter(|c| !"[]:*?/\\'".contains(*c)).take(31).collect(); if !n.is_empty() { sh.set_name(n)?; } let (b, dt, dh) = (Format::new().set_bold(), Format::new().set_num_format("dd/mm/yyyy"), Format::new().set_num_format("dd/mm/yyyy hh:mm"));
    if t.rows.len() > 1_048_575 { bail!("o Excel aceita até 1.048.575 linhas") } for (c, x) in t.cols.iter().enumerate() { sh.write_string_with_format(0, c as u16, x, &b)?; }
    for (l, r) in t.rows.iter().enumerate() { for (c, v) in r.iter().enumerate() { let (l, c) = (l as u32 + 1, c as u16); match v { V::Null => {} V::Num(n) => { sh.write_number(l, c, *n)?; } V::Bool(b) => { sh.write_boolean(l, c, *b)?; } V::Date(d) => { sh.write_number_with_format(l, c, *d, if d.fract() == 0.0 { &dt } else { &dh })?; } v => { sh.write_string(l, c, v.txt().chars().take(32_767).collect::<String>())?; } } } } sh.autofit(); sh.set_freeze_panes(1, 0)?; Ok(wb.save_to_buffer()?)
}
pub fn dados_em(a: &Value, t: &Tab, n: &str) -> Result<Value> { match s(a, "formato")? { "csv" => saida(a, &format!("{n}.csv"), "text/csv", &csv_de(t)?), "xlsx" => saida(a, &format!("{n}.xlsx"), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", &xlsx_de(t, n)?), "json" => saida(a, &format!("{n}.json"), "application/json", serde_json::to_string_pretty(&t.rows.iter().map(|r| t.cols.iter().cloned().zip(r.iter().map(V::js)).collect::<serde_json::Map<_, _>>()).collect::<Vec<_>>())?.as_bytes()), f => bail!("formato desconhecido: {f}") } }
fn exportar_dados(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?;
    let (n, t) = if let Some(q) = a["dax"].as_str() { ("Consulta".to_owned(), dax::consultar(&m, q)?) } else if let Some(t) = a["tabela"].as_str() { (t.to_owned(), dax::consultar(&m, &format!("'{}'", t.replace('\'', "''")))?) } else { let p = pag_ref(&d, s(a, "pagina")?)?; let id = s(a, "id")?; let v = lista(p, "visuais").iter().find(|v| txt(v, "id") == id).ok_or_else(|| anyhow!("visual não encontrado"))?; let r = calcular(&d, &m, v, &filtros_de(&d, p, id), &[], &json!({}), 400.0, 300.0, false)?; let n = titulo(v, &m); (if n.is_empty() { txt(v, "tipo").into() } else { n }, tab_visual(txt(v, "tipo"), &r.dados)) };
    dados_em(a, &t, &n.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " "))
}

// ---------- narrativa, anomalia e fluxo ----------
fn acha_visual<'a>(d: &'a Value, a: &Value) -> Result<(&'a Value, &'a Value)> { let p = pag_ref(d, s(a, "pagina")?)?; let id = s(a, "id")?; Ok((p, lista(p, "visuais").iter().find(|v| txt(v, "id") == id).ok_or_else(|| anyhow!("visual não encontrado"))?)) }
fn resumir(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let p = pag_ref(&d, s(a, "pagina")?)?; let ev = dax::Ev::new(&m); let um = a["id"].as_str(); let (mut ps, mut vs) = (vec![], vec![]); let sel = lista(a, "selecao");
    for v in lista(p, "visuais") { if um.is_some_and(|i| i != txt(v, "id")) || v["oculto"] == true && um.is_none() { continue } if ["texto", "forma", "imagem", "botao", "segmentacao", "narrativa", "fluxo", "script", "metas", "perguntas", "nav_paginas", "nav_marcadores"].contains(&txt(v, "tipo")) { continue } let t = if um.is_some() { String::new() } else { titulo(v, &m) }; if let Some((a, b)) = texto::resumo(&ev, v, &t, vs.len()) { ps.extend(a); vs.extend(b) } if ps.len() >= 12 { break } }
    if ps.is_empty() { bail!("não há dados para resumir") } let fs = filtros_de(&d, p, ""); let mut q = texto::Vivos::novo(&ev, vec![&fs, sel]); let mut t = std::collections::HashMap::new(); for x in &vs { t.insert(txt(x, "id").to_owned(), q.texto(x)?); }
    let l: Vec<String> = ps.iter().map(|p| lista(p, "r").iter().map(|r| t.get(txt(r, "v")).map_or(txt(r, "t"), |x| x.as_str())).collect()).collect(); Ok(json!({"texto": l.join("\n"), "rico": ps, "valores": vs}))
}
fn valor_texto(c: &Ctx, a: &Value) -> Result<Value> { let (d, m) = com_modelo(c, a)?; let fs = match a["pagina"].as_str() { Some(p) => filtros_de(&d, pag_ref(&d, p)?, ""), None => vec![] }; let ev = dax::Ev::new(&m); let t = texto::Vivos::novo(&ev, vec![&fs]).texto(&a["valor"])?; Ok(json!({"texto": t})) }
fn explicar_anomalia(c: &Ctx, a: &Value) -> Result<Value> { let (d, m) = com_modelo(c, a)?; let (p, v) = acha_visual(&d, a)?; let fs = filtros_de(&d, p, txt(v, "id")); let ev = dax::Ev::new(&m); texto::explica(&ev, v, vec![&fs, lista(a, "selecao")], a["ponto"].as_u64().ok_or_else(|| anyhow!("falta 'ponto'"))? as usize, lista(a, "campos")) }
fn fluxos_do_bi(_: &Ctx, _: &Value) -> Result<Value> { so_core::outro_app("fluxos", "listar", &json!({})) }
fn fluxo_disparar(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let (p, v) = acha_visual(&d, a)?; if txt(v, "alvo").is_empty() { bail!("escolha o fluxo do botão") } let fs = filtros_de(&d, p, txt(v, "id")); let mut l = vec![];
    if !lista(&v["campos"], "valores").is_empty() { let ev = dax::Ev::new(&m); let r = grade::tabela(&ev, &Pedido { visual: v, fora: vec![&fs, lista(a, "selecao")], destacar: &[], nivel: 0, expandir: false, caminho: &[] }, 1000)?; for x in lista(&r, "linhas") { l.push(json!(lista(&r, "colunas").iter().zip(x.as_array().into_iter().flatten()).map(|(k, x)| (txt(k, "nome").to_owned(), x[0].clone())).collect::<serde_json::Map<_, _>>())) } }
    so_core::outro_app("fluxos", "executar", &json!({"fluxo": v["alvo"], "entradas": {"linhas": l, "relatorio": rel(a)?, "pagina": p["nome"]}, "esperar_s": 20}))
}
/// Perguntas que o próprio modelo responde: medidas e números por campos de poucos valores.
fn sugestoes(m: &Modelo) -> Value {
    let nome = |s: &str| s.rsplit('.').next().unwrap_or(s).to_lowercase(); let mut vs: Vec<String> = m.meds.iter().filter(|x| x.ast.is_ok() && !x.oculta).map(|x| x.nome.to_lowercase()).collect(); let (mut ds, mut dt) = (vec![], vec![]);
    for t in m.tabs.iter().filter(|t| !t.oculta) { for c in t.cols.iter().filter(|c| !c.oculta) { if c.auto_de.is_some() { continue } if c.e_data() { dt.push(nome(&c.nome)) } else if c.numerica() { let n = nome(&c.nome); if !n.ends_with("id") && !n.starts_with("id") { vs.push(n) } } else if (2..=200).contains(&c.dict.len()) { ds.push(nome(&c.nome)) } } }
    let mut o: Vec<String> = vec![]; for (i, v) in vs.iter().take(3).enumerate() { if let Some(d) = ds.get(i % ds.len().max(1)) { o.push(format!("{v} por {d}")) } } if let (Some(v), Some(d)) = (vs.first(), dt.first()) { o.push(format!("{v} por {d}")) } if let (Some(v), Some(d)) = (vs.first(), ds.first()) { o.push(format!("top 3 {d} por {v}")) } if let Some(v) = vs.first() { o.push(format!("{v}")) } o.dedup(); json!(o)
}

// ---------- IA local ----------
fn ia_narrativa(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let p = pag_ref(&d, s(a, "pagina")?)?; let mut q = String::new();
    for v in lista(p, "visuais") { let t = txt(v, "tipo"); if a["id"].as_str().is_some_and(|i| i != txt(v, "id")) || ["texto", "forma", "imagem", "botao", "segmentacao", "narrativa", "nav_paginas", "nav_marcadores"].contains(&t) { continue } let Ok(r) = calcular(&d, &m, v, &filtros_de(&d, p, txt(v, "id")), &[], &json!({}), 400.0, 300.0, false) else { continue }; let t2 = tab_visual(t, &r.dados); q += &format!("## {}\n{}\n", titulo(v, &m), t2.cols.join(" | ")); for l in t2.rows.iter().take(15) { q += &(l.iter().map(|v| match v { V::Num(n) => crate::fmt::numero(*n, if n.fract() == 0.0 { 0 } else { 2 }, true), v => v.txt() }).collect::<Vec<_>>().join(" | ") + "\n") } if q.len() > 6000 { break } }
    if q.is_empty() { bail!("não há dados para resumir nesta página") } let ped = if txt(a, "pedido").is_empty() { "Escreva de 3 a 5 frases com os principais destaques." } else { txt(a, "pedido") };
    Ok(json!({"texto": c.ai("Você resume relatórios em português do Brasil. Use só os números fornecidos, sem inventar, sem listas nem markdown.", &format!("{ped}\n\nDados:\n{q}"))?.trim(), "dados": q}))
}
fn ia_perguntar(c: &Ctx, a: &Value) -> Result<Value> {
    let (_, m) = com_modelo(c, a)?; let q = s(a, "pergunta")?.to_lowercase(); if q.trim().is_empty() { bail!("escreva a pergunta") }
    let nz = |s: &str| s.to_lowercase().chars().map(|c| match c { 'á' | 'â' | 'ã' | 'à' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' => 'u', 'ç' => 'c', '_' | '.' => ' ', c => c }).collect::<String>(); let mut resto = format!(" {} ", nz(&q));
    // reconhece campos pelo nome, do mais longo para o mais curto
    let mut nomes: Vec<(String, Value, bool)> = m.meds.iter().filter(|x| x.ast.is_ok()).map(|x| (nz(&x.nome), json!({"medida": x.nome}), true)).collect(); for t in &m.tabs { if t.oculta { continue } for c in t.cols.iter().filter(|c| !c.oculta) { nomes.push((nz(c.nome.rsplit('.').next().unwrap_or(&c.nome)), json!({"tabela": t.nome, "coluna": c.nome}), c.numerica() && c.auto_de.is_none())) } } nomes.sort_by_key(|x| std::cmp::Reverse(x.0.len()));
    let (mut vals, mut dims) = (vec![], vec![]); for (n, f, v) in nomes { if n.len() > 1 { let raiz = n.trim_end_matches('s'); if let Some(p) = resto.find(&format!(" {raiz}")) { let fim = p + 1 + raiz.len(); if resto[fim..].starts_with([' ', 's', '?', ',', '.']) { resto.replace_range(p + 1..fim, &"#".repeat(raiz.len())); if v { vals.push((p, f)) } else { dims.push((p, f)) } } } } }
    vals.sort_by_key(|x| x.0); dims.sort_by_key(|x| x.0); let op = [("media", "media"), ("maior valor", "maximo"), ("maximo", "maximo"), ("minimo", "minimo"), ("mediana", "mediana"), ("quantos", "contagem"), ("quantidade de", "contagem")].iter().find(|(k, _)| resto.contains(k)).map(|x| x.1);
    let mut vis = json!({"campos": {}, "formato": {}}); let como;
    if vals.is_empty() && dims.is_empty() {
        let campos: Vec<String> = m.meds.iter().map(|x| format!("medida:{}", x.nome)).chain(m.tabs.iter().flat_map(|t| t.cols.iter().filter(|c| !c.oculta && c.auto_de.is_none()).map(move |c| format!("{}[{}]", t.nome, c.nome)))).take(80).collect(); let r = c.ai("Responda só com um JSON {\"valor\":\"campo\",\"eixo\":\"campo\"}, usando exatamente nomes da lista.", &format!("Campos: {}\nPergunta: {q}", campos.join(", ")))?; let j: Value = r.find('{').and_then(|i| r.rfind('}').map(|f| &r[i..=f])).and_then(|x| serde_json::from_str(x).ok()).ok_or_else(|| anyhow!("não entendi a pergunta; cite o nome de um campo"))?;
        let ac = |k: &str| -> Option<Value> { let x = txt(&j, k); if let Some(n) = x.strip_prefix("medida:") { return m.med(n).map(|i| json!({"medida": m.meds[i].nome})) } let (t, c) = x.split_once('[')?; let (t, c) = m.campo(t, c.trim_end_matches(']')).ok()?; Some(json!({"tabela": m.tabs[t].nome, "coluna": m.tabs[t].cols[c].nome})) }; if let Some(v) = ac("valor") { vals.push((0, v)) } if let Some(v) = ac("eixo") { dims.push((0, v)) } como = "ia"; if vals.is_empty() && dims.is_empty() { bail!("não entendi a pergunta; cite o nome de um campo") }
    } else { como = "campos" }
    let mut vs: Vec<Value> = vals.into_iter().map(|x| x.1).collect(); if let Some(o) = op { for v in &mut vs { if v["medida"].is_null() { v["op"] = json!(o) } } } let mut ds: Vec<Value> = dims.into_iter().map(|x| x.1).collect(); if vs.is_empty() { let mut f = ds[0].clone(); f["op"] = json!("contagem"); vs.push(f); if op == Some("contagem") || resto.contains("quantos") { ds.remove(0); } }
    let data = ds.first().is_some_and(|f| m.campo(txt(f, "tabela"), txt(f, "coluna")).is_ok_and(|(t, c)| { let k = &m.tabs[t].cols[c]; k.e_data() || k.auto_de.is_some() })); vis["tipo"] = json!(if ds.is_empty() { "cartao" } else if resto.contains("tabela") || resto.contains("lista") { "tabela" } else if resto.contains("pizza") { "pizza" } else if data { "linha" } else { "barras" });
    let n = resto.split_whitespace().skip_while(|w| *w != "top" && *w != "principais" && *w != "maiores").nth(1).and_then(|x| x.parse::<u64>().ok()); if vis["tipo"] == "tabela" { vis["campos"]["valores"] = json!(ds.iter().chain(&vs).collect::<Vec<_>>()) } else { if let Some(d) = ds.first() { vis["campos"]["eixo"] = json!([d]); if let Some(n) = n { let mut f = d.clone(); f["topn"] = json!({"n": n, "por": vs[0]}); vis["filtros"] = json!([f]) } } if ds.len() > 1 && vs.len() == 1 { vis["campos"]["legenda"] = json!([ds[1]]) } vis["campos"]["valores"] = json!(vs) }
    confere_visual(&vis, &m)?; vis["titulo"] = json!(titulo(&vis, &m)); Ok(json!({"visual": vis, "como": como}))
}

#[cfg(test)]
mod testes;
#[cfg(test)]
mod provas;
#[cfg(test)]
mod provas9;
#[cfg(test)]
mod provas11;
#[cfg(test)]
mod provas12;
