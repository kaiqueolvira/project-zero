// O que cada comando que abre menu tem dentro: a busca de comandos (Alt+Q) acha esses também. O que o app não tem é ignorado.
export const DENTRO = {
  ev_menu_cat: ['ev_sem_cat'], categorizar: ['cat_padrao', 'sem_categoria', 'categoria_nova'], etapas_menu: ['etapas'], visoes: ['escolher_colunas', 'editar_visao', 'visao_nova', 'visao_outras', 'visao_original', 'gerir_visoes'],
  rotulo_por: ['rotulos_editar'], smime_menu: ['smime_assinar', 'smime_cifrar', 'certificados'], anexar_menu: ['anexar', 'anexar_item'], assinar: ['assinatura_nova'], fundo_menu: ['fundo_cor', 'fundo_imagem', 'cor_linhas'],
  modelos_menu: ['guardar_modelo', 'guardar_trecho', 'modelo_abrir_oft', 'mala_direta', 'por_campo', 'por_componente', 'responder_modelo', 'gerir_modelos'],
  tarefa_nova: ['tarefa_hoje', 'tarefa_amanha', 'tarefa_semana', 'tarefa_proxima', 'tarefa_data'], marcas_todas: ['marcas_editar'], equipe_menu: ['equipe_compartilhar', 'equipe_conversa', 'equipe_link', 'equipe_entrar', 'equipe_avisos', 'equipe_sinc', 'equipe_pasta'],
};
