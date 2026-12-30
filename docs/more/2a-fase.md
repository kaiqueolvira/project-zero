# 2ª fase: o que depende de rede

Nada daqui foi construído, e não há botão morto para isso nos apps. Todos pedem servidor, contas ou outras pessoas do outro lado.

| Produto | O que faz | Por que ficou fora | O que já existe localmente |
|---|---|---|---|
| Teams | Conversa, reuniões, chamadas | Precisa de servidor, contas e transporte de áudio e vídeo | Nada equivalente; tarefas e notas cobrem o registro de reunião |
| SharePoint | Sites, bibliotecas e permissões da equipe | Só faz sentido com várias pessoas e controle de acesso | `arquivos`, `listas` e `blocos`, para uma pessoa |
| Exchange | Enviar e receber e-mail | Precisa de IMAP, SMTP ou API, e senha guardada com segurança | `agenda` importa .eml, .ics e .vcf e guarda rascunhos |
| Viva Engage | Rede social da empresa | Precisa de pessoas e servidor | Nada |
| Bookings | Página pública para marcar horário | Precisa de página na internet e avisos | `agenda` tem o calendário |
| Forms | Formulário respondido por outros | Precisa de link público para coletar | `listas` recebe respostas por .csv |
| Entra | Contas e login da empresa | É serviço de identidade | Nada; o app é de um só usuário |
| Intune | Gerenciar aparelhos | Precisa de agente e servidor | Nada |
| Defender | Proteção contra ameaças | É produto de segurança com atualização constante | Nada; os apps tratam arquivo aberto como não confiável |
| Purview | Retenção, auditoria, classificação | Só faz sentido com dados de uma empresa inteira | Nada |

## Também na 2ª fase, dentro dos apps feitos
- Edição por várias pessoas ao mesmo tempo (`quadro`, `blocos`, `notas`, `planos`)
- Compartilhar por link e publicar (`historias`, `midia`, `arquivos`)
- Avisos por e-mail (`planos`, `listas`, `agenda`)

## Ordem sugerida
1. E-mail por IMAP e SMTP na `agenda`, com a senha no cofre do Windows. 2. Compartilhar arquivos na rede local. 3. Edição conjunta.
