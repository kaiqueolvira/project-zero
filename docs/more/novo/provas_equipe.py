"""Provas da pasta da equipe, comuns a vários apps: escreve docs/more/novo/provas_<app>.txt com o que os testes `equipe` provam.
Depois: python -X utf8 docs/more/novo/tsv.py <app> --vale (só com os testes passando no programa atual)."""
C="R('equipe_compartilhar', 'Compartilhar'"; Tc="await menu('Compartilhar')"; L="R('equipe_link', 'Copiar link'"; Tl="'link copiado'"
E="R('equipe_entrar', 'Entrar em item compartilhado'"; Te="'pelo link'"; Pv="R('equipe_parar', 'Parar de compartilhar'"; Tp="'continua com a Ana'"
F="R('equipe_fechar_porta', 'Só quem já está'"; Tf="'porta fechada'"; M="R('equipe_citar', 'Citar'"; Tm="'Ana citada'"; S="R('equipe_sinc', 'Sincronizar agora'"; Ts="'Tudo em dia'"
A="R('equipe_avisos', 'Avisos da equipe'"; Ta="getByText('Beto mudou')"; Pr="cmd(\"equipe_presenca\""; Tpr="'Beto vê a Ana'"; V="Acesso de "; Tv="'Ana intacta'"
N="R('equipe_novo_link', 'Trocar o link'"; Tn="'link antigo morre '"; Ro="R('equipe_rotulo', 'Rótulo'"; Tro="'rótulo no Beto'"; Re="R('equipe_reagir', 'Reagir'"; Tre="getByText('👍 1')"
Le="cmd(\"equipe_leitura\""; Tle="getByText('leu 60%')"; Po="pela pasta da equipe, de rede ou de um serviço já instalado"
P={
'notas':[(87,'Escrito por',"'só do Beto'"),(193,"'autores_ver'","'esconder autores'"),(194,"'tudo_lido'","'tudo lido'"),(204,Ro,Tro),(251,C,Tc,Po),(252,Pr,"'Ana citada'",Po),(253,S,Ts,Po),(378,S,Ts),(379,"'por_ler'" if False else 'export const porLer',"press('Control+q')")],
'planos':[(10,Pv,Tp,'quem entrou sai pelo mesmo botão'),(11,C,Tc,Po),(77,M,Tm),(147,C,"'portfólio no Beto'",Po)],
'tarefas':[(31,L,Te,Po),(32,F,Tf),(33,Pv,Tp),(93,S,Ts),(107,A,Ta)],
'listas':[(163,'Só eu vejo',"'outra pessoa não vê'"),(206,M,Tm),(262,C,Tc,Po),(271,V,Tv),(272,'itens_de',"'só os próprios'"),(273,'rascunhos',"'rascunho da Ana escondido'")],
'quadro':[(46,"R('equipe_responder', 'Responder'","'conversa no Beto'"),(109,"R('equipe_conduzir', 'Todos seguem a minha visão'","'todos seguem quem conduz'"),(110,"R('equipe_seguir', 'Seguir alguém'","'parou de seguir'"),(111,'.eq-cs',"locator('.eq-cs span'"),(112,Pr,Tpr),(113,C,Tc,Po),(114,V,Tv),(115,L,Tl)],
'blocos':[(14,C,Tc,Po),(15,E,Te),(54,M,Tm),(132,A,Ta),(133,C,"'página cita o componente no Beto'",Po),(135,C,"'componente no Beto'"),(136,Pr,Tpr),(137,V,Tv),(139,Ro,Tro)],
'historias':[(82,C,Tc,Po),(83,L,Te,Po),(85,'Senha para abrir a página',"'conteúdo cifrado'"),(86,N,Tn),(87,V,"'chegou na Ana'"),(88,"'codigo_site', 'Código para site'","frameLocator('iframe')"),(90,'podeCopiar',"'nem duplicar'"),(91,Le,"'abriu uma vez'"),(92,Le,"'leu tudo'"),(102,C,Tc)],
'video':[(8,C,Tc,Po),(200,C,"'kit no Beto'",Po)],
'midia':[(65,"'cap_link', 'Copiar link do capítulo'","'link do capítulo'"),(67,M,Tm),(68,Re,Tre),(92,C,"'lista e mídia no Beto'",Po),(128,Le,"getByText('leu 80%')"),(135,C,Tc,Po),(136,"'link_tempo', 'Copiar link deste instante'","'link do instante'"),(137,"'codigo_site', 'Código para site'","'página toca o arquivo'")],
'assistente':[(14,L,Tl,Po),(15,Pv,Tp),(44,C,"'prompt no Beto'",Po)],
'arquivos':[(4,'Para você',"'.comp', { hasText: 'novo.txt' }"),(6,'Mudado por',"'só do Beto'"),(7,'Compartilhados',"'Da equipe, para entrar'"),(9,E,"'entrou'"),(21,"'eq_pedir', 'Pedir arquivos'","'Beto - nf.txt', 'entregue'" if False else "'pedido chega'"),(32,'Mudado por',"'só do Beto'"),(46,V,"Acesso de Beto"),(47,"'eq_comentar', 'Comentar'","'conversa no Beto'"),(75,"'eq_assinatura', 'Pedir assinatura'","'a assinatura chega'"),(121,C,"'Beto recebe'",Po),(122,"R('equipe_validade', 'Validade'","'2999-01-01', 'validade'"),(123,"'eq_codigo', 'Código para site'","'código'"),(124,S,"'segue ligado depois de renomear'",Po),(125,"'eq_ajustes', 'Ajustes da troca'","'pasta fora'"),(126,"'eq_pausar', 'Pausar por um tempo'","'volta em 8 horas'"),(127,"'eq_liberar', 'Deixar só na equipe'","'saiu do disco'"),(128,"'eq_sempre', 'Sempre neste computador'","data-sit=fixo"),(129,'data-sit',"data-sit=nuvem"),(130,"'eq_backup', 'Copiar pastas do Windows'","'só o que mudou'"),(132,'limite_kbs',"'respeita o limite de velocidade'")],
}
# Internet (cartão, acervo), e-mail e componentes: partes `web`, `acervo`, `email` e `componente`.
Ab="Acervo da internet"; Ac="'a imagem entrou'"; W="web_cartao"; Se="busca só quando a pessoa pede, em acervos de licença livre"
Q={
'notas':[(78,"P('enviar_email'","'assunto e arquivo'",'pela Agenda'),(79,'secoes_notas',"'virou página'",'uma regra da Agenda guarda no Notas o que chega com o assunto ou remetente escolhido'),(93,'acervo_abrir',Ac,Se),(113,W,"'cartão com imagem, resumo e endereço'",'cartão com capa; o vídeo abre no navegador'),(114,W,"'cartão com imagem, resumo e endereço'",'cartão com título, resumo e imagem; o site abre no navegador'),(115,"'Componente do Blocos'","r_componente",'componentes do Blocos'),(255,'web_guardar',"'texto, imagem e origem'",'pelo endereço da página'),(285,'email_anexos',"'opções na tela'",''),(380,"P('enviar_email'","'pelo teclado'",'')],
'quadro':[(50,'acervo_abrir',Ac,Se),(55,W,"'imagem no cartão'",'cartão com capa; o vídeo abre no navegador'),(57,"'Componente do Blocos'","componente: async",'componentes do Blocos')],
'historias':[(50,W,"'cartão sem resposta fica com o endereço'",'cartão com o endereço do formulário'),(57,'acervo_abrir',"'sugestão do próprio texto'",Se),(59,'youtube-nocookie',"'vídeo online toca na página depois do clique'",'')],
'estudio':[(15,'acervo_abrir',Ac,Se),(16,'acervo_abrir',"'ilustrações'",Se)],
'video':[(38,'acervo_abrir',"mais('video', 'Rio')",Se),(39,'acervo_abrir',Ac,Se),(40,'acervo_abrir',"mais('musica', 'Chuva')",Se),(41,'acervo_abrir',"'efeitos'",Se),(42,'acervo_abrir',"'gifs'",Se),(43,'acervo_abrir',"'só em pé'",Se)],
'blocos':[(55,"cartaoWeb","'sem marcar, não lê o endereço'",'cartão com título, resumo e imagem do arquivo'),(82,"componentes_blocos","'marcada no Blocos'",'na mensagem da Agenda, no Notas e no Quadro')],
}
for a,l in Q.items(): P[a]=P.get(a,[])+l
if __name__=='__main__':
    for a,l in P.items(): open(f'docs/more/novo/provas_{a}.txt','w',encoding='utf8',newline='\n').write('\n'.join('¦'.join(map(str,(x[0],*x[1:3],x[3] if len(x)>3 else 'pela pasta da equipe'))) for x in l)+'\n')
