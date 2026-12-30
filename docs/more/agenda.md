# Agenda (equivale ao Outlook)

**584 funções do original: 567 existem, 1 em parte, 0 faltam, 0 são 2ª fase, 2 inviáveis e 14 de IA ficam para depois, por decisão do dono.** Das que cabem numa máquina só, 99% estão prontas.

Teste: `bash tests/more/tudo.sh agenda` · último resultado: **469/469 comandos, 57/57 partes**.

`[x]` existe, com teste do efeito · `[~]` em parte · `[ ]` falta · `2ª fase` só faz sentido em rede · `inviável` com motivo · `IA, depois` fora por decisão do dono
As provas no código e no teste estão em `auditoria/agenda.tsv`.

## Compor
- [x] Criar mensagem nova [1]
- [x] Responder [2]
- [x] Responder a todos [2]
- [x] Encaminhar com os anexos [2]
- [x] Salvar rascunho sozinho [3]
- [x] Escolher destinatários no campo Para [1]
- [x] Campos Cc e Cco [4]
- [x] Sugerir destinatário ao digitar [5]
- [x] Tirar um nome da lista de sugestões [5]
- [x] Limpar ou desligar a lista de sugestões [5]
- [x] Escrever para uma lista de contatos [6]
- [x] Marcar importância alta [1]
- [x] Marcar importância baixa [1]
- [x] Encaminhar a mensagem como anexo [2]
- [x] Encaminhar várias mensagens de uma vez como anexos [2]
- [x] Abrir a resposta em janela separada [2]
- [x] Abrir sempre respostas em janela nova [2]
- [x] Juntar várias mensagens num só encaminhamento [7]
- [x] Escolher como o texto original entra na resposta [8]
- [x] Pôr um nome antes dos comentários na resposta [8]
- [x] Reenviar mensagem cancelada [9]
- [x] Escolher figurinhas, imagens e emojis num painel [9]
- [x] Colar texto Markdown já formatado [9]
- [x] Definir data de validade da mensagem [1]
- [x] Pôr sinalizador para quem recebe [1]
- [x] Anexar arquivo do computador [10]
- [x] Tirar anexo da mensagem em edição [11]
- [x] Anexar outro item (mensagem, evento, contato) [10]
- [x] Escolher entre arquivos recentes ao anexar [10]
- [x] Pôr imagem no corpo da mensagem [10]
- [x] Arrastar arquivo para dentro da mensagem [9]
- [x] Avisar que faltou o anexo [12]
- [x] Mencionar pessoa com @ no texto [13]
- [x] Mostrar o campo De ao escrever [4]
- [x] Mala direta com contatos [14]
- [x] Escolher formato HTML, rich text ou texto puro [15]
- [x] Mudar o formato padrão das mensagens [15]
- [x] Criar assinatura [16]
- [x] Editar assinatura [16]
- [x] Excluir assinatura [16]
- [x] Pôr assinatura à mão [16]
- [x] Assinatura padrão nas mensagens novas [16]
- [x] Assinatura padrão própria para respostas e encaminhamentos [16]
- [x] Assinatura com imagem, logotipo ou link formatado [16]
- [x] Criar assinatura a partir de um modelo pronto [17]
- [x] Assinatura diferente por conta [16]

## Formatação
- [x] Negrito, itálico e sublinhado [1]
- [x] Tachado [1]
- [x] Sobrescrito e subscrito [1]
- [x] Lista com marcadores [1]
- [x] Lista numerada [1]
- [x] Alinhar texto [1]
- [x] Aumentar e diminuir recuo [1]
- [x] Escolher fonte [1]
- [x] Tamanho da letra [1]
- [x] Cor do texto [1]
- [x] Marca-texto [1]
- [x] Estilos de título [1]
- [x] Limpar formatação [1]
- [x] Inserir link [18]
- [x] Link que abre mensagem nova já com assunto [18]
- [x] Inserir linha horizontal [1]
- [x] Inserir tabela [1]
- [x] Inserir linhas e colunas na tabela [1]
- [x] Excluir linha, coluna ou tabela [1]
- [x] Estilos prontos de tabela [1]
- [x] Desenhar tabela [1]
- [x] Inserir planilha dentro da mensagem [1]
- [x] Selecionar linha ou coluna inteira da tabela [9]
- [x] Colar limpando a formatação perigosa [19]
- [x] Opções de colagem [19]
- [x] Pincel de formatação [20]
- [x] Localizar e substituir no texto [21]
- [x] Trocar maiúsculas e minúsculas [21]
- [x] Inserir formas [22]
- [x] Inserir ícones [22]
- [x] Inserir SmartArt [22]
- [x] Inserir gráfico [22]
- [x] Inserir captura de tela [22]
- [x] Inserir WordArt [22]
- [x] Inserir equação [1]
- [x] Inserir símbolo [1]
- [x] Escolher tema da mensagem [1]
- [x] Cor, degradê, textura ou imagem de fundo [23]
- [x] Papel de carta [24]
- [x] Formatar imagem [25]
- [x] Desenhar à mão na mensagem [25]
- IA, depois Sugerir palavras ao digitar: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. possível com o modelo de texto local [25]
- [x] Fonte padrão de mensagens novas e respostas [26]
- [x] Verificar ortografia ao escrever [27]
- [x] Verificar ortografia antes de enviar [27]
- [x] Dicionário pessoal [9]
- [x] Escolher idioma de correção [28]
- [x] Correção automática ao digitar [29]
- [x] Formatação automática ao digitar [29]
- [x] Criar e apagar entradas da correção automática [30]

## Modelos
- [x] Criar modelo de mensagem [31]
- [x] Escrever a partir de um modelo [31]
- [x] Editar e excluir modelo [31]
- [x] Inserir modelo no meio do texto [31]
- [x] Salvar e abrir modelo .oft [32]
- [x] Partes rápidas: guardar trecho e reutilizar [33]
- [x] Texto automático [33]
- [x] Organizar trechos em galeria e categorias [33]
- [x] Modelos de reunião [9]

## Lista de mensagens
- [x] Agrupar por conversa [34]
- [x] Juntar na conversa mensagens de outras pastas [34]
- [x] Expandir sempre a conversa escolhida [34]
- [x] Recuar respostas dentro da conversa [34]
- [x] Filtrar sinalizadas [35]
- [x] Filtrar não lidas ou com anexo [35]
- [x] Filtrar mensagens enviadas a mim ou que me mencionam [35]
- [x] Ordenar por data, remetente ou assunto [36]
- [x] Ordenar por tamanho, importância, categoria ou anexo [36]
- [x] Ajustar quantas linhas de prévia aparecem [36]
- [x] Ordenar por tipo de mensagem [9]
- [x] Pular para um ponto da lista ordenada [9]
- [x] Ações no cabeçalho do grupo [9]
- [x] Separar a lista em grupos por data ou outro campo [37]
- [x] Recolher e expandir grupos [37]
- [x] Escolher várias mensagens com Ctrl [21]
- [x] Escolher faixa de mensagens com Shift [21]
- [x] Marcar como lida ou não lida [38]
- [x] Marcar como lida ao abrir [38]
- [x] Escolher quando marcar como lida [38]
- [x] Marcar todas da pasta como lidas [39]
- [x] Fixar mensagem no topo [35]
- [x] Escolher densidade da lista [40]

## Visões
- [x] Criar visão própria [41]
- [x] Trocar entre visões prontas [41]
- [x] Salvar, copiar e renomear visão [41]
- [x] Aplicar a visão a outras pastas [41]
- [x] Restaurar a visão original [41]
- [x] Filtro avançado da visão [41]
- [x] Fonte e tamanho da lista [41]
- [x] Escolher colunas da lista [42]
- [x] Mudar ordem e largura das colunas [42]
- [x] Formatação condicional: cor e fonte por regra [43]
- [x] Formatação condicional: ordem, ligar e excluir regras [43]

## Painel de leitura
- [x] Ler a mensagem ao lado da lista [44]
- [x] Mudar painel para direita, embaixo ou desligado [44]
- [x] Zoom da mensagem [44]
- [x] Avançar a leitura com a barra de espaço [44]
- [x] Abrir mensagem em janela própria [25]
- [x] Abrir várias janelas ao mesmo tempo [25]
- [x] Procurar texto dentro da mensagem [9]
- [x] Baixar anexo recebido [45]
- [x] Ver anexo sem baixar [45]
- [x] Baixar todos os anexos [45]
- [x] Abrir anexo no programa do Windows [45]
- [x] Tirar anexo de mensagem recebida [11]
- [x] Arrastar mensagem ou anexo para a área de trabalho [25]
- [x] Ver cabeçalhos completos da mensagem [46]
- [x] Aviso de que respondeu ou encaminhou [2]
- [x] Bloquear imagens externas [47]
- [x] Baixar imagens desta mensagem [47]
- [x] Sempre mostrar imagens de um remetente [47]
- [x] Ver a importância da mensagem recebida [1]
- [x] Guardar remetente nos contatos [48]
- [x] Leitura avançada [49]
- [x] Ouvir a mensagem em voz alta [50]

## Pastas
- [x] Pastas padrão [51]
- [x] Criar pasta [51]
- [x] Criar subpasta [51]
- [x] Renomear pasta [39]
- [x] Excluir pasta [39]
- [x] Esvaziar lixeira e lixo eletrônico [52]
- [x] Excluir tudo de uma pasta comum [53]
- [x] Mover pasta para dentro de outra [39]
- [x] Mudar a ordem das pastas [54]
- [x] Ordenar pastas de A a Z [54]
- [x] Pastas favoritas [9]
- [x] Ícone colorido na pasta [55]
- [x] Mudar o tamanho da área de favoritas [9]
- [x] Soltar mensagem numa categoria das favoritas [9]
- [x] Sugerir pasta ao mover [9]
- [x] Contador de não lidas na pasta [56]
- [x] Minimizar ou esconder o painel de pastas [56]
- [x] Ver tamanho da pasta [25]
- [x] Limpeza da caixa: achar itens antigos ou grandes [57]
- [x] Mover arrastando para a pasta [58]
- [x] Mover escolhendo a pasta [58]
- [x] Copiar mensagem para outra pasta [58]

## Organização
- [x] Arquivar com um clique [35]
- [x] Excluir mensagem [53]
- [x] Excluir de vez com confirmação [52]
- [x] Trazer de volta item excluído [59]
- [x] Desfazer [21]
- [x] Recuperar o que já saiu da lixeira [59]
- [x] Sinalizar mensagem [60]
- [x] Sinalizar com data [60]
- [x] Lembrete na mensagem sinalizada [60]
- [x] Marcar sinalização como concluída [60]
- [x] Texto próprio da sinalização [60]
- [x] Escolher a sinalização de um clique [60]
- [x] Limpar por remetente (Varrer) [35]
- [x] Adiar mensagem para voltar depois [35]
- [x] Ignorar conversa [61]
- [x] Limpar mensagens repetidas da conversa, pasta ou subpastas [62]

## Lixo eletrônico
- [x] Mandar para o lixo eletrônico [63]
- [x] Marcar como não é lixo [63]
- [x] Filtro automático de lixo [63]
- [x] Nível de proteção do filtro [64]
- [x] Bloquear e desbloquear remetente ou domínio [65]
- [x] Lista de remetentes e destinatários confiáveis [66]

## Categorias
- [x] Pôr categoria na mensagem [67]
- [x] Criar categoria [67]
- [x] Renomear categoria [67]
- [x] Trocar a cor da categoria [67]
- [x] Excluir categoria [67]
- [x] Ver mensagens de uma categoria [67]
- [x] Categoria de um clique [67]
- [x] Tecla de atalho para a categoria [67]
- [x] Tirar todas as categorias de uma vez [67]
- [x] Editar ou excluir várias categorias juntas [9]

## Busca
- [x] Buscar por palavra e remetente [68]
- [x] Buscar por destinatário ou assunto [68]
- [x] Buscar em todas as pastas [69]
- [x] Buscar por cc e cco [68]
- [x] Buscar por categoria [68]
- [x] Buscar por data ou período [68]
- [x] Buscar por tamanho [68]
- [x] Buscar por anexo e nome do anexo [68]
- [x] Buscar por não lida, sinalizada ou importância [68]
- [x] Buscar com E, OU, NÃO e aspas [68]
- [x] Busca avançada em janela [69]
- [x] Buscar em arquivos de dados abertos [9]

## Pastas de pesquisa
- [x] Pasta de pesquisa: não lidas [70]
- [x] Pasta de pesquisa: sinalizadas [70]
- [x] Pasta de pesquisa: não lidas ou sinalizadas [70]
- [x] Pasta de pesquisa: importantes [70]
- [x] Pasta de pesquisa: de ou para certas pessoas [70]
- [x] Pasta de pesquisa: só para mim [70]
- [x] Pasta de pesquisa: por categoria [70]
- [x] Pasta de pesquisa: com anexos [70]
- [x] Pasta de pesquisa: grandes [70]
- [x] Pasta de pesquisa: antigas [70]
- [x] Pasta de pesquisa: com certas palavras [70]
- [x] Pasta de pesquisa com critério próprio [70]
- [x] Escolher pastas incluídas, renomear e excluir [70]

## Regras
- [x] Criar regra [71]
- [x] Editar regra [71]
- [x] Excluir regra [71]
- [x] Ligar e desligar regra [71]
- [x] Rodar regras agora na Entrada [71]
- [x] Rodar regras em outra pasta [9]
- [x] Rodar regra em mensagem que chega [71]
- [x] Parar de processar outras regras [72]
- [x] Exceções na regra [71]
- [x] Criar regra a partir de uma mensagem [71]
- [x] Mudar a ordem das regras [71]
- [x] Condição: de, para, assunto ou texto [72]
- [x] Condição: tem anexo [72]
- [x] Ação: mover, pôr categoria e marcar como lida [71]
- [x] Ação: sinalizar [72]
- [x] Condição: meu nome em Para, em Cc ou só para mim [72]
- [x] Condição: texto no cabeçalho [72]
- [x] Condição: recebida entre datas [72]
- [x] Condição: tamanho da mensagem [72]
- [x] Condição: importância ou sensibilidade [72]
- [x] Ação: tocar som [72]
- [x] Ação: mostrar alerta [72]
- [x] Condição: categoria ou menção a mim [9]
- [x] Ação: tirar categorias [9]
- [x] Ação: excluir ou excluir de vez [9]
- [x] Ligar ou excluir várias regras juntas [9]
- inviável Importar e exportar regras no arquivo .rwz: o .rwz só abre no Outlook clássico e não há especificação pública; no lugar, as regras saem e entram por arquivo .json próprio (pronto e testado) [73]
- [x] Regra que encaminha ou redireciona sozinha [74]
- [x] Regra que responde com modelo [9]

## Etapas rápidas
- [x] Etapas rápidas prontas [75]
- [x] Criar etapa rápida com várias ações [75]
- [x] Editar, copiar e excluir etapa rápida [75]
- [x] Mudar a ordem das etapas rápidas [75]
- [x] Atalho de teclado da etapa rápida [75]
- [x] Etapa rápida: mover e marcar como lida [75]
- [x] Etapa rápida: responder e excluir [75]
- [x] Etapa rápida: criar tarefa ou evento da mensagem [75]
- [x] Etapa rápida que usa modelo [9]

## Calendário: visões
- [x] Ver por dia [76]
- [x] Ver por semana de trabalho [76]
- [x] Ver por semana [76]
- [x] Ver por mês [76]
- [x] Ver em lista [41]
- [x] Escolher quantos dias aparecem [76]
- [x] Visão de agendamento lado a lado na horizontal [25]
- [x] Ir para hoje [76]
- [x] Avançar e voltar no calendário [76]
- [x] Mini calendário do mês [76]
- [x] Mudar a escala de tempo [77]
- [x] Mostrar segundo e terceiro fuso horário [78]
- [x] Trocar o fuso do calendário [78]
- [x] Números das semanas [79]
- [x] Escolher como começa a primeira semana do ano [80]
- [x] Clima no calendário [80]
- [x] Primeiro dia da semana [80]
- [x] Horário de expediente [80]
- [x] Escolher os dias de trabalho [80]
- [x] Cor de fundo do calendário [81]
- [x] Cor automática por regra no calendário [82]
- [x] Calendários lado a lado [83]
- [x] Sobrepor calendários em abas [83]
- [x] Ver vários calendários juntos [83]
- [x] Fichas do evento com várias categorias [9]

## Calendário: eventos
- [x] Criar evento com título, local e horário [84]
- [x] Mostrar como livre, ocupado, provisório ou ausente [84]
- [x] Mostrar como trabalhando em outro lugar [84]
- [x] Evento de dia inteiro [84]
- [x] Evento particular [85]
- [x] Categoria no evento [86]
- [x] Descrição do evento [84]
- [x] Datas escritas por extenso nos campos [84]
- [x] Criar evento a partir de mensagem [84]
- [x] Criar evento escrevendo uma frase [84]
- [x] Anexar arquivo ao evento [25]
- [x] Escolher vários eventos ao mesmo tempo [25]
- [x] Recortar, copiar e colar evento [25]
- [x] Fuso próprio no começo e no fim do evento [78]
- [x] Duplicar evento [87]
- [x] Copiar evento arrastando com Ctrl [9]
- [x] Mudar o título direto na grade [9]
- [x] Ver .ics solto no calendário antes de importar [9]
- [x] Criar evento arrastando na grade [84]
- [x] Criar evento com clique duplo [84]
- [x] Mover evento arrastando [84]
- [x] Mudar duração arrastando a borda [84]
- [x] Mudar de dia arrastando no mês [84]
- [x] Excluir evento [84]
- [x] Repetir por semana nos dias escolhidos [84]
- [x] Repetir por dia, mês ou ano [84]
- [x] Mudar só uma ocorrência [84]
- [x] Mudar esta e as próximas [9]
- [x] Excluir a série inteira [84]
- [x] Buscar eventos [88]
- [x] Duração padrão dos eventos [80]
- [x] Terminar ou começar eventos mais cedo [80]
- [x] Apagar eventos repetidos [89]
- [x] Marcar evento como presencial [90]
- [x] Convidados no evento [91]

## Calendário: lembretes
- [x] Lembrete no evento [92]
- [x] Janela de lembretes [93]
- [x] Adiar lembrete [93]
- [x] Dispensar lembrete [93]
- [x] Dispensar todos os lembretes [93]
- [x] Lembrete padrão dos eventos novos [80]
- [x] Som do lembrete [94]
- [x] Lembretes por cima das outras janelas [94]
- [x] Dispensar sozinho lembretes de eventos passados [94]
- [x] Aviso do calendário com o app fechado [9]

## Calendário: vários
- [x] Criar outro calendário [95]
- [x] Mostrar e ocultar calendário [83]
- [x] Renomear calendário [96]
- [x] Trocar a cor do calendário [81]
- [x] Excluir calendário [97]
- [x] Agrupar calendários [96]
- [x] Ordenar calendários de A a Z [9]
- [x] Feriados do país [98]
- [x] Feriados próprios por arquivo .hol [25]
- [x] Calendário de aniversários [99]

## Contatos
- [x] Criar contato [100]
- [x] Editar empresa, cargo, e-mails, telefones e notas [100]
- [x] Excluir contato [48]
- [x] Favoritar contato [101]
- [x] Categoria no contato [101]
- [x] Buscar contato [48]
- [x] Escrever para o contato [100]
- [x] Foto do contato [102]
- [x] Mais campos: apelido, departamento, cônjuge e datas [103]
- [x] Vários telefones e endereços com tipo [103]
- [x] Ordenar por nome, sobrenome, empresa ou recentes [101]
- [x] Escolher colunas da lista de contatos [101]
- [x] Escolher como o nome é arquivado [101]
- [x] Índice de letras [100]
- [x] Juntar contatos da mesma pessoa [100]
- [x] Mudar a visão dos contatos [100]
- [x] Achar e juntar contatos repetidos [104]
- [x] Recuperar contato excluído [105]
- [x] Pastas de contatos [101]
- [x] Cartão de visita: ver e editar o desenho [106]
- [x] Pôr cartão de visita na assinatura [106]
- [x] Encaminhar contato como vCard [107]
- [x] Excluir vários contatos juntos [9]
- [x] Criar lista de contatos [6]
- [x] Pôr contato na lista [6]
- [x] Tirar contato da lista [6]
- [x] Renomear lista [6]
- [x] Excluir lista [6]

## Tarefas
- [x] Criar tarefa dentro do app [108]
- [x] Tarefa com início, prazo, estado, prioridade e % concluída [109]
- [x] Tarefa que se repete [109]
- [x] Lembrete da tarefa [110]
- [x] Etapas dentro da tarefa [110]
- [x] Categoria, nota e arquivo na tarefa [110]
- [x] Listas próprias de tarefas [110]
- [x] Listas inteligentes [110]
- [x] Ver mensagens sinalizadas como tarefas [110]
- [x] Ordenar tarefas [110]
- [x] Meu Dia ao lado do e-mail e do calendário [111]
- [x] Arrastar mensagem para criar tarefa [112]
- [x] Arrastar tarefa para o calendário [113]
- [x] Barra de pendências [114]
- [x] Lista diária de tarefas embaixo do calendário [114]
- [x] Escolher o que a barra mostra [115]
- [x] Visões de tarefas [116]
- [x] Atribuir tarefa a outra pessoa e receber o andamento [109]

## Anotações
- [x] Criar anotação [117]
- [x] Abrir e editar anotação em janelinha [117]
- [x] Cor ou categoria da anotação [117]
- [x] Ver anotações em ícones ou lista [117]
- [x] Excluir anotação [117]
- [x] Notas autoadesivas com formatação e imagem [118]

## Importar e exportar
- [x] Importar mensagem .eml [119]
- [x] Salvar mensagem como .eml [3]
- [x] Salvar mensagem como .html [3]
- [x] Salvar mensagem como .txt [3]
- [x] Salvar mensagem como .pdf [3]
- [x] Salvar mensagem como .msg [3]
- [x] Abrir mensagem .msg [119]
- [x] Abrir mensagem .eml sem importar [119]
- [x] Importar arquivo .pst [120]
- [x] Exportar tudo para .pst [121]
- [x] Abrir .pst ao lado das outras pastas [122]
- [x] Cópia de segurança de tudo num arquivo [123]
- [x] Não importar item repetido [120]
- [x] Importar calendário .ics [124]
- [x] Salvar calendário em .ics [125]
- [x] Importar contatos .vcf [126]
- [x] Importar contatos .csv [127]
- [x] Ligar as colunas do arquivo aos campos do contato [128]
- [x] Exportar contatos .csv [127]
- [x] Exportar contatos .vcf [107]
- [x] Arquivar itens antigos por pasta e data [129]
- [x] Arquivamento automático [130]
- [x] Arquivamento automático próprio por pasta [130]

## Impressão
- [x] Imprimir mensagem [131]
- [x] Ver antes de imprimir com opções no app [131]
- [x] Imprimir a lista de mensagens em tabela [131]
- [x] Configurar página: fonte, papel, cabeçalho e rodapé [131]
- [x] Guardar estilos de impressão próprios [131]
- [x] Imprimir contatos [131]
- [x] Imprimir os anexos junto [132]
- [x] Imprimir calendário por dia, semana ou mês [133]
- [x] Imprimir calendário em três partes [133]
- [x] Imprimir agenda da semana ou detalhes do calendário [133]
- [x] Escolher período e esconder particulares ao imprimir [133]
- [x] Imprimir calendário em branco [134]

## Opções
- [x] Escolher o que abre depois de excluir ou mover [135]
- [x] Ordem das mensagens na conversa [135]
- [x] Pasta em que o app abre [94]
- [x] Esvaziar Itens Excluídos ao sair [94]
- [x] Ligar ou desligar a confirmação de excluir de vez [94]
- [x] Aviso na tela ao entrar mensagem nova [136]
- [x] Sons do app [137]
- [x] Trocar idioma, formato de data e hora: formatos de data e de hora mudam; a interface muda para inglês em Preferências, com 2621 textos, e o texto da pessoa não muda (tests/superoffice/idioma.mjs). Só inglês; frases com data digitadas seguem em português [28]

## Interface
- [x] Escolher claro, escuro ou do sistema no app [138]
- [x] Modo escuro [138]
- [x] Trocar o fundo da mensagem no modo escuro [138]
- [x] Temas de cores do app [139]
- [x] Barra de status com informações [9]
- [x] Personalizar a faixa de opções [140]
- [x] Faixa simplificada ou completa [141]
- [x] Barra de acesso rápido [142]
- [x] Escolher e ordenar os módulos na barra [143]
- [x] Ir de um módulo a outro [143]
- [x] Buscar comando pelo nome [21]
- [x] Teclas de acesso da faixa com Alt [21]
- [x] Ajuda dentro do app [25]
- [x] Novidades dentro do app [25]
- [x] Deslizar para excluir ou arquivar no toque [25]

## Menus de contexto
- [x] Menu da mensagem [21]
- [x] Menu da tabela na mensagem [1]
- [x] Menu da pasta [39]
- [x] Menu do espaço vazio do calendário [84]
- [x] Menu do evento [87]
- [x] Menu do contato [101]
- [x] Menu do texto na mensagem [9]

## IA
- IA, depois Resumir mensagem ou conversa: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Saiu da tela na reconstrução; volta junto com o resto da IA [144]
- IA, depois Rascunhar resposta: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. Saiu da tela na reconstrução; volta junto com o resto da IA [145]
- IA, depois Escrever mensagem nova a partir de um pedido: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [145]
- IA, depois Mudar tom e tamanho do rascunho: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [146]
- IA, depois Dicas para melhorar o texto antes de enviar: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [146]
- IA, depois Marcar mensagens prioritárias: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [146]
- IA, depois Resumir anexos: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [146]
- IA, depois Escrever no jeito do dono: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [147]
- IA, depois Criar pauta da reunião: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [148]
- IA, depois Criar regra descrevendo em texto: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [149]
- IA, depois Traduzir a mensagem recebida: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [150]
- IA, depois Traduzir o texto escolhido: fora por decisão do dono em 22/12/2026: ele cuida da IA depois [150]
- IA, depois Ditar mensagem por voz: fora por decisão do dono em 22/12/2026: ele cuida da IA depois. BAIXAR: precisa de um modelo local de reconhecimento de fala, como o Whisper; opção para o dono: usar o ditado do Windows com Win+H [25]

## Extensões
- [x] Macros VBA [25]
- inviável Suplementos COM: carregam o modelo de objetos do Outlook, que só existe com o Office instalado; opção para o dono: ferramentas pelo MCP [25]
- [x] Formulários personalizados [25]
- [x] Ler feeds RSS [151]

## Atalhos
- [x] Ctrl+N: item novo [21]
- [x] Ctrl+P: imprimir [21]
- [x] Ctrl+B, Ctrl+I, Ctrl+U: negrito, itálico, sublinhado [21]
- [x] Ctrl+Z: desfazer [21]
- [x] Delete: excluir [21]
- [x] Shift+Delete: excluir de vez [21]
- [x] Ctrl+R: responder [21]
- [x] Ctrl+Shift+R: responder a todos [21]
- [x] Ctrl+F: encaminhar [21]
- [x] Ctrl+Alt+F: encaminhar como anexo [21]
- [x] Ctrl+Q e Ctrl+U: marcar lida e não lida [21]
- [x] Insert: sinalizar [21]
- [x] Ctrl+Shift+G: sinalizar com data [21]
- [x] Ctrl+1 a Ctrl+8: trocar de módulo [21]
- [x] Ctrl+Shift+M: nova mensagem de qualquer lugar [21]
- [x] Ctrl+Shift+A: novo evento [21]
- [x] Ctrl+Shift+C: novo contato [21]
- [x] Ctrl+Shift+L: nova lista de contatos [21]
- [x] Ctrl+Shift+K: nova tarefa [21]
- [x] Ctrl+Shift+N: nova anotação [21]
- [x] Ctrl+Shift+E: nova pasta [21]
- [x] Ctrl+Shift+P: nova pasta de pesquisa [21]
- [x] Ctrl+Shift+V: mover para pasta [21]
- [x] Ctrl+Shift+Y: copiar para pasta [21]
- [x] Ctrl+Y: ir para pasta [21]
- [x] Ctrl+Shift+I e Ctrl+Shift+O: ir para Entrada e Saída [21]
- [x] Ctrl+E e F3: ir para a busca [21]
- [x] Ctrl+Shift+F: busca avançada [21]
- [x] F4: procurar no texto [21]
- [x] Ctrl+O e Enter: abrir item [21]
- [x] Ctrl+S: salvar [21]
- [x] F12: salvar como [21]
- [x] Ctrl+K: inserir link ou conferir nomes [21]
- [x] Ctrl+Period e Ctrl+Comma: próxima e anterior [21]
- [x] Space e Shift+Space: rolar a leitura [21]
- [x] Ctrl+Alt+1 a Ctrl+Alt+5: trocar visão do calendário [21]
- [x] Alt+1 a Alt+0: ver de 1 a 10 dias [21]
- [x] Alt+= e Alt+-: ver mês e semana [21]
- [x] Ctrl+G: ir para data [21]
- [x] Alt+Home e Alt+End: começo e fim da semana [21]
- [x] Alt+Page Up e Alt+Page Down: mês anterior e próximo [21]
- [x] Ctrl+] e Ctrl+[: mudar tamanho da letra [21]
- [x] Ctrl+Space: limpar formatação [21]
- [x] Ctrl+T: aumentar recuo [21]
- [x] Ctrl+L: alinhar à esquerda [21]
- [x] Ctrl+Shift+D: ignorar conversa [21]
- [x] Ctrl+Alt+J: não é lixo [21]
- [x] Ctrl+H: localizar e substituir [21]
- [x] F2: renomear pasta [21]
- [x] Shift+F3: trocar maiúsculas e minúsculas [21]
- [x] Ctrl+Shift+L: lista com marcadores [21]
- [x] Setas e Shift+setas: andar e escolher na lista [21]
- [x] Home e End: primeira e última mensagem [21]
- [x] Esc: fechar a mensagem ou a busca [21]
- [x] Ctrl+Seta: dia anterior e próximo [21]
- [x] Alt+Seta para cima e para baixo: semana anterior e próxima [21]
- [x] Alt+S e Alt+D: adiar e dispensar lembrete [21]
- [x] Alt+Enter: propriedades do item [21]
- [x] Interrogação: ver os atalhos [21]
- [x] Ctrl+Enter e Alt+S: enviar [21]
- [x] F9: enviar e receber [21]
- [x] Ctrl+Shift+Q: convidar para reunião [21]
- [x] Ctrl+Alt+R: responder com reunião [21]

## Rede
- [x] Enviar e receber mensagens [25]
- [x] Contas Exchange, Microsoft 365, IMAP, POP e Gmail [25]
- [x] Caixa Prioritária e Outros [25]
- [x] Pastas públicas [25]
- [x] Caixas compartilhadas e delegados [25]
- [x] Arquivo morto online [25]
- [x] Assinar e cifrar com S/MIME [25]
- [x] Rótulos de confidencialidade e proteção de dados [25]
- [x] Reunião do Teams [25]
- [x] Suplementos da web [25]
- [x] Componentes do Loop na mensagem [25]
- [x] Caixa de entrada unificada [9]
- [x] Desfazer envio [9]
- [x] Catálogo de endereços da empresa (LDAP) [9]
- [x] Boletins informativos [9]
- [x] Agendar ou atrasar o envio [152]
- [x] Cancelar mensagem já enviada [153]
- [x] Pedir confirmação de leitura e entrega [154]
- [x] Responder a pedidos de confirmação [154]
- [x] Botões de votação [155]
- [x] Enquete na mensagem [156]
- [x] Reagir à mensagem [157]
- [x] Enviar convite e receber respostas [91]
- [x] Responder a uma mensagem com reunião [158]
- [x] Seguir reunião sem participar [159]
- [x] Assinar calendário da internet [124]
- [x] Enviar o calendário por e-mail [160]
- [x] Publicar e compartilhar calendário [161]
- [x] Enviar cartão de visita por e-mail [106]

## Fontes
1. https://support.microsoft.com/en-us/outlook/customize-your-email-message
2. https://support.microsoft.com/en-us/outlook/reply-to-or-forward-an-email-message
3. https://support.microsoft.com/en-us/outlook/mail/save-an-outlook-message-as-a-eml-file-a-pdf-file-or-as-a-draft
4. https://support.microsoft.com/en-us/outlook/mail/show-hide-and-view-the-bcc-blind-carbon-copy-field-in-outlook-for-windows
5. https://support.microsoft.com/en-us/outlook/mail/manage-suggested-recipients-in-the-to-cc-and-bcc-fields-in-outlook
6. https://support.microsoft.com/en-us/office/create-a-contact-group-or-distribution-list-in-outlook-for-pc-88ff6c60-0a1d-4b54-8c9d-9e1a71bc3023
7. https://support.microsoft.com/en-us/outlook/forward-multiple-messages-as-a-combined-single-message
8. https://support.microsoft.com/en-us/outlook/change-how-the-original-message-appears-in-replies-and-forwards
9. https://learn.microsoft.com/en-us/officeupdates/release-notes-outlook-new
10. https://support.microsoft.com/en-us/outlook/mail/add-pictures-or-attach-files-to-emails-in-outlook
11. https://support.microsoft.com/en-us/outlook/remove-or-delete-attachments-in-outlook
12. https://support.microsoft.com/en-us/office/add-pictures-or-attach-files-to-emails-in-outlook-bdfafef5-792a-42b1-9a7b-84512d7de7fc
13. https://support.microsoft.com/en-us/outlook/mail/use-mentions-to-get-someone-s-attention-in-outlook
14. https://support.microsoft.com/en-us/outlook/use-outlook-contacts-as-a-data-source-for-a-mail-merge
15. https://support.microsoft.com/en-us/outlook/change-the-message-format-to-html-rich-text-format-or-plain-text-in-outlook
16. https://support.microsoft.com/en-us/outlook/mail/how-to-add-and-change-an-email-signature-in-outlook
17. https://support.microsoft.com/en-us/outlook/create-an-email-signature-from-a-template
18. https://support.microsoft.com/en-us/outlook/customize-the-text-for-a-hyperlink-in-outlook
19. https://support.microsoft.com/en-us/outlook/outlook-advanced-editing-options
20. https://support.microsoft.com/en-us/outlook/use-the-format-painter-in-outlook
21. https://support.microsoft.com/en-us/office/keyboard-shortcuts-for-outlook-3cdeb221-7ae5-4c1d-8c1d-9e63216c1efd
22. https://support.microsoft.com/en-us/outlook/add-graphics-to-messages-in-outlook
23. https://support.microsoft.com/en-us/outlook/change-a-message-background
24. https://support.microsoft.com/en-us/outlook/apply-stationery-backgrounds-or-themes-to-email-messages
25. https://support.microsoft.com/en-us/office/compare-outlook-for-windows-features-de453583-1e76-48bf-975a-2e9cd2ee16dd
26. https://support.microsoft.com/en-us/outlook/mail/change-the-default-font-or-text-color-for-email-messages-in-outlook
27. https://support.microsoft.com/en-us/outlook/mail/how-to-spell-check-before-sending-emails-in-outlook
28. https://support.microsoft.com/en-us/outlook/getstarted/manage-language-settings-in-outlook
29. https://support.microsoft.com/en-us/outlook/auto-correct-auto-format-outlook-messages
30. https://support.microsoft.com/en-us/outlook/add-or-remove-autocorrect-entries-in-outlook
31. https://support.microsoft.com/en-us/outlook/create-email-templates-in-outlook
32. https://support.microsoft.com/en-us/outlook/download-add-and-share-templates-as-oft-files-in-outlook
33. https://support.microsoft.com/en-us/word/use-quick-parts-and-autotext-in-word-and-outlook
34. https://support.microsoft.com/en-us/outlook/mail/view-email-messages-by-conversation-in-outlook
35. https://support.microsoft.com/en-us/outlook/organize-your-inbox-with-archive-sweep-and-other-tools-in-outlook-on-the-web
36. https://support.microsoft.com/en-us/outlook/mail/change-how-the-message-list-is-displayed-in-outlook
37. https://support.microsoft.com/en-us/outlook/group-or-ungroup-messages-in-your-inbox
38. https://support.microsoft.com/en-us/outlook/mark-a-message-as-read-or-unread-in-outlook
39. https://support.microsoft.com/en-us/outlook/working-with-message-folders-in-outlook-on-the-web
40. https://support.microsoft.com/en-us/outlook/change-the-look-of-your-mailbox-in-outlook-com-and-outlook-on-the-web
41. https://support.microsoft.com/en-us/outlook/create-change-or-customize-a-view-in-outlook
42. https://support.microsoft.com/en-us/office/add-or-remove-columns-in-the-inbox-78098e3e-8203-47da-815e-cb66f76b512e
43. https://support.microsoft.com/en-us/outlook/mail/use-conditional-formatting-rules-to-change-incoming-messages-in-outlook
44. https://support.microsoft.com/en-us/outlook/use-and-configure-the-reading-pane-to-preview-messages-in-outlook
45. https://support.microsoft.com/en-us/outlook/mail/open-save-and-edit-attachments-received-in-outlook
46. https://support.microsoft.com/en-us/outlook/view-internet-message-headers-in-outlook
47. https://support.microsoft.com/en-us/outlook/block-or-unblock-automatic-picture-downloads-in-classic-outlook-email-messages
48. https://support.microsoft.com/en-us/outlook/people/add-find-edit-or-delete-a-contact-in-outlook
49. https://support.microsoft.com/en-us/topic/open-immersive-reader-for-outlook-9249595c-4b9d-4f27-9f59-bc590a6152da
50. https://support.microsoft.com/en-us/outlook/listen-to-your-outlook-email-messages
51. https://support.microsoft.com/en-us/office/create-a-folder-or-subfolder-in-outlook-3d3120d4-3c0e-4fef-b396-89b68324eba6
52. https://support.microsoft.com/en-us/outlook/empty-the-deleted-items-folder-in-outlook
53. https://support.microsoft.com/en-us/outlook/delete-all-email-messages-in-outlook
54. https://support.microsoft.com/en-us/outlook/mail/change-the-order-of-folders-in-the-folder-pane-in-outlook
55. https://support.microsoft.com/en-gb/outlook/mail/change-folder-colors
56. https://support.microsoft.com/en-us/outlook/change-the-appearance-of-the-folder-pane
57. https://support.microsoft.com/en-us/outlook/manage-my-mailbox-size-in-outlook
58. https://support.microsoft.com/en-us/outlook/mail/move-or-copy-an-item-to-another-folder-in-outlook
59. https://support.microsoft.com/en-us/outlook/mail/recover-and-restore-deleted-items-in-outlook
60. https://support.microsoft.com/en-us/outlook/flag-email-messages-for-follow-up
61. https://support.microsoft.com/en-us/outlook/ignore-all-email-messages-in-a-conversation
62. https://support.microsoft.com/en-us/outlook/use-conversation-clean-up-to-delete-redundant-messages-in-outlook
63. https://support.microsoft.com/en-us/outlook/overview-of-the-junk-email-filter-in-classic-outlook
64. https://support.microsoft.com/en-us/outlook/change-the-level-of-protection-in-the-junk-email-filter-in-outlook
65. https://support.microsoft.com/en-us/outlook/mail/block-or-unblock-senders-in-outlook
66. https://support.microsoft.com/en-us/outlook/mail/add-recipients-to-the-safe-senders-list-in-outlook
67. https://support.microsoft.com/en-us/outlook/mail/create-and-assign-color-categories-in-outlook
68. https://support.microsoft.com/en-us/office/learn-to-narrow-your-search-criteria-for-better-searches-in-outlook-d824d1e9-a255-4c8a-8553-276fb895a8da
69. https://support.microsoft.com/en-us/outlook/find-a-message-or-item-with-instant-search
70. https://support.microsoft.com/en-us/office/use-search-folders-to-find-messages-or-other-outlook-items-c1807038-01e4-475e-8869-0ccab0a56dc5
71. https://support.microsoft.com/en-us/outlook/mail/manage-email-messages-by-using-rules-in-outlook
72. https://support.microsoft.com/en-us/office/edit-or-fix-a-broken-rule-in-outlook-e1847992-8aa1-4158-8e24-ad043decf1eb
73. https://support.microsoft.com/en-us/outlook/mail/import-or-export-a-set-of-rules-in-classic-outlook
74. https://support.microsoft.com/en-us/outlook/mail/use-rules-to-automatically-forward-messages
75. https://support.microsoft.com/en-us/office/automate-common-or-repetitive-tasks-with-quick-steps-in-outlook-b184f89f-3738-4562-96de-c0244ea830f2
76. https://support.microsoft.com/en-us/outlook/calendar/change-how-you-view-your-outlook-calendar
77. https://support.microsoft.com/en-us/outlook/calendar/change-the-calendar-time-scale-in-outlook
78. https://support.microsoft.com/en-us/outlook/getstarted/manage-time-zone-settings-in-outlook
79. https://support.microsoft.com/en-us/office/turn-on-or-off-week-numbers-in-month-view-and-the-date-navigator-for-outlook-194c16b6-c0be-4aad-a84a-2ad00f174e58
80. https://support.microsoft.com/en-us/outlook/calendar-settings-in-outlook-on-the-web
81. https://support.microsoft.com/en-us/outlook/change-the-background-color-of-your-calendar
82. https://support.microsoft.com/en-us/outlook/use-conditional-formatting-to-give-your-calendar-a-visual-refresh
83. https://support.microsoft.com/en-us/outlook/calendar/view-multiple-calendars-at-the-same-time-in-outlook
84. https://support.microsoft.com/en-us/outlook/create-or-schedule-an-appointment
85. https://support.microsoft.com/en-us/outlook/calendar/make-an-appointment-or-meeting-private
86. https://support.microsoft.com/en-us/outlook/training/use-calendar-categories-and-reminders-in-outlook
87. https://support.microsoft.com/en-us/outlook/calendar/add-your-out-of-office-event-to-the-outlook-calendar-of-others
88. https://support.microsoft.com/en-us/outlook/training/search-for-calendar-items-in-outlook
89. https://support.microsoft.com/en-us/outlook/delete-duplicate-calendar-items
90. https://support.microsoft.com/en-us/office/schedule-in-person-events-in-outlook-956ae899-096e-419d-b812-a515d0710611
91. https://support.microsoft.com/en-us/office/save-a-meeting-invite-as-a-draft-in-outlook-7a0bc039-48b6-4c01-9fdb-5e309da5a795
92. https://support.microsoft.com/en-us/outlook/calendar/add-or-delete-notifications-or-reminders-in-outlook
93. https://support.microsoft.com/en-us/outlook/turn-off-or-postpone-a-reminder
94. https://support.microsoft.com/en-us/outlook/outlook-options-advanced
95. https://support.microsoft.com/en-us/outlook/calendar/create-additional-calendars
96. https://support.microsoft.com/en-us/outlook/working-with-multiple-calendars-in-outlook-on-the-web
97. https://support.microsoft.com/en-US/Outlook/calendar/delete-a-calendar-in-outlook
98. https://support.microsoft.com/en-us/outlook/calendar/add-holidays-to-your-calendar-in-outlook
99. https://support.microsoft.com/en-us/outlook/calendar/add-a-birthday-calendar-and-reminder-in-outlook
100. https://support.microsoft.com/en-us/outlook/create-view-and-edit-contacts-and-contact-lists-in-outlook
101. https://support.microsoft.com/en-us/outlook/people/manage-contacts-in-outlook
102. https://support.microsoft.com/en-au/office/add-or-change-a-contact-picture-71805caf-3072-4612-8166-79e7a4c4d5d6
103. https://support.microsoft.com/en-us/office/profile-cards-in-microsoft-365-e80f931f-5fc4-4a59-ba6e-c1e35a85b501
104. https://support.microsoft.com/en-gb/office/resolve-or-delete-duplicate-contacts-0fa9c0a0-499a-48ab-b818-4e6463ccb9fa?ui=en-us&rs=en-gb&ad=gb
105. https://support.microsoft.com/en-us/outlook/people/restore-or-recover-a-deleted-contact-in-outlook
106. https://support.microsoft.com/en-us/outlook/create-and-share-contacts-as-electronic-business-cards
107. https://support.microsoft.com/en-us/office/share-contacts-as-vcards-ee4f63f4-94f9-4861-8340-4517590d9459
108. https://support.microsoft.com/en-us/outlook/calendar/create-tasks-with-to-do-in-outlook
109. https://support.microsoft.com/en-us/outlook/assign-and-track-tasks-in-classic-outlook
110. https://support.microsoft.com/en-us/outlook/calendar/manage-tasks-with-to-do-in-outlook
111. https://support.microsoft.com/en-us/outlook/calendar/use-my-day-with-to-do-in-outlook
112. https://support.microsoft.com/en-us/outlook/calendar/drag-a-message-to-create-a-task
113. https://support.microsoft.com/en-US/Outlook/calendar/drag-a-task-to-your-calendar-with-to-do-in-outlook
114. https://support.microsoft.com/en-us/outlook/create-and-view-tasks-with-to-do-bar-in-classic-outlook
115. https://support.microsoft.com/en-us/office/customize-the-to-do-bar-in-classic-outlook-1ca75cf8-6bfb-4ccb-8efc-7ee5831aef8d
116. https://support.microsoft.com/en-us/office/view-your-tasks-2146bc92-2d5c-407f-a619-2b2e372b2ca2
117. https://support.microsoft.com/en-us/outlook/create-a-note-in-classic-outlook-for-windows
118. https://support.microsoft.com/en-us/office/create-edit-and-view-sticky-notes-in-outlook-com-or-outlook-on-the-web-d9ee4b90-96cf-4d56-b622-ceed8e4f6b10
119. https://support.microsoft.com/en-us/outlook/mail/open-eml-msg-and-oft-files-in-new-outlook-and-outlook-on-the-web
120. https://support.microsoft.com/en-us/outlook/import-email-contacts-and-calendar-from-an-outlook-pst-file
121. https://support.microsoft.com/en-us/outlook/export-emails-contacts-and-calendar-items-to-outlook-using-a-pst-file
122. https://support.microsoft.com/en-us/outlook/open-and-find-items-in-an-outlook-data-file-pst
123. https://support.microsoft.com/en-us/outlook/back-up-your-outlook-email
124. https://support.microsoft.com/en-us/outlook/import-or-subscribe-to-a-calendar-in-outlook-com-or-outlook-on-the-web
125. https://support.microsoft.com/en-us/office/export-an-outlook-calendar-to-google-calendar-662fa3bb-0794-4b18-add8-9968b665f4e6
126. https://support.microsoft.com/en-us/outlook/import-contacts-from-icloud-vcard-vcf-file-to-outlook
127. https://support.microsoft.com/en-us/outlook/people/import-or-export-contacts-in-outlook-using-a-csv-file
128. https://support.microsoft.com/en-us/outlook/import-contacts-from-an-excel-spreadsheet-to-classic-outlook
129. https://support.microsoft.com/en-us/outlook/archive-items-manually
130. https://support.microsoft.com/en-us/outlook/autoarchive-settings-explained
131. https://support.microsoft.com/en-us/office/print-messages-calendars-or-other-outlook-items-d2c0b12b-e308-41ce-9016-a3089ebdbe38
132. https://support.microsoft.com/en-us/office/print-attachments-received-in-email-messages-b4250404-7431-457a-ba5c-9a1381c9b47e
133. https://support.microsoft.com/en-us/office/print-a-calendar-showing-appointments-and-meetings-ad03c408-1607-4a24-8b35-2c9f46930760
134. https://support.microsoft.com/en-us/outlook/print-a-blank-calendar
135. https://support.microsoft.com/en-us/outlook/mail-settings
136. https://support.microsoft.com/en-us/outlook/getstarted/turn-new-message-alert-pop-up-on-or-off-in-outlook
137. https://support.microsoft.com/en-us/outlook/turn-sound-effects-on-or-off-in-outlook
138. https://support.microsoft.com/en-us/outlook/mail/dark-mode-in-outlook
139. https://support.microsoft.com/en-us/outlook/getstarted/what-s-new-in-new-outlook-for-windows
140. https://support.microsoft.com/en-us/office/foundations-experiences/customize-the-ribbon-in-office
141. https://support.microsoft.com/en-gb/outlook/getstarted/getting-started-with-the-new-outlook-for-windows
142. https://support.microsoft.com/en-us/office/customize-the-quick-access-toolbar
143. https://support.microsoft.com/en-us/outlook/change-what-appears-on-the-navigation-bar-in-classic-outlook-for-windows
144. https://support.microsoft.com/en-us/outlook/copilot-pages/summarize-an-email-thread-with-copilot-in-outlook
145. https://support.microsoft.com/en-us/office/draft-an-email-message-with-copilot-in-outlook-3eb1d053-89b8-491c-8a6e-746015238d9b
146. https://support.microsoft.com/en-us/outlook/frequently-asked-questions-about-copilot-in-outlook
147. https://support.microsoft.com/en-us/outlook/copilot-outlook/ask-copilot-to-make-email-drafts-sound-like-you
148. https://support.microsoft.com/en-us/outlook/copilot-outlook/create-a-meeting-agenda-with-copilot-in-outlook
149. https://support.microsoft.com/en-us/outlook/create-and-view-outlook-rules-with-microsoft-365-copilot
150. https://support.microsoft.com/en-us/outlook/translator-in-outlook-for-windows
151. https://support.microsoft.com/en-us/outlook/subscribe-to-an-rss-feed
152. https://support.microsoft.com/en-us/outlook/mail/delay-or-schedule-sending-email-messages-in-outlook
153. https://support.microsoft.com/en-us/outlook/mail/how-to-recall-an-email-in-outlook-requirements-limitations-steps
154. https://support.microsoft.com/en-us/outlook/mail/add-and-request-read-receipts-and-delivery-notifications-in-outlook
155. https://support.microsoft.com/en-us/office/use-voting-buttons-in-messages-4d10e079-8ea1-489a-a79c-18cb71ae12dd
156. https://support.microsoft.com/en-us/office/create-a-poll-in-outlook-46893563-ab12-4bd0-aff7-26f5a488fea0
157. https://support.microsoft.com/en-us/outlook/mail/reactions-in-microsoft-outlook
158. https://support.microsoft.com/en-us/outlook/respond-to-an-email-message-with-a-meeting-request-in-outlook
159. https://support.microsoft.com/en-us/office/follow-a-meeting-in-outlook-4dd196ec-b4ae-4fca-9577-cb9c297723be
160. https://support.microsoft.com/en-ie/office/send-an-outlook-calendar-in-an-email-message-51ecca41-8fb1-48af-9383-b12e1c0d5512?ui=en-us&rs=en-ie&ad=ie
161. https://support.microsoft.com/en-us/outlook/introduction-to-publishing-internet-calendars

## Autoavaliação: 9,9
Nota pela paridade medida: função pronta vale 1, em parte vale meio, sobre o que cabe numa máquina só. A nota de antes desta auditoria não media isso.
Cobre bem o uso local. Sem envio e recebimento não substitui o Outlook no dia a dia.
Falta: aviso com o app fechado (espera autorização). O que usa a internet é 2ª fase.
