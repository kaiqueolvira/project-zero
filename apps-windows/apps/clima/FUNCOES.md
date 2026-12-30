# Clima: o que faz

Situações: **feito e testado** (teste automático ou visto no palco, com previsão inventada) · **feito, não testado de verdade** · **não dá**.

| Função do original | Situação | Observação |
|---|---|---|
| Tempo de agora, sensação, máxima e mínima | feito e testado | |
| Hora por hora | feito e testado | Próximas 24 horas ou as horas de qualquer dia da lista |
| 10 dias | feito e testado | O original mostra até 30; previsão além de 16 dias não existe na fonte |
| Vento, umidade, chuva, UV, sol, pressão, visibilidade, nuvens, ar e lua | feito e testado | A lua é calculada no PC |
| Várias cidades, com a principal | feito e testado | Até 30 |
| °C/°F e km/h, m/s, mph | feito e testado | |
| Ver sem internet | feito e testado | Mostra a última previsão guardada e diz de quando é |
| Aviso de chuva a caminho | feito e testado | Pela chance de chuva das próximas 12 horas |
| Mapas de radar, satélite e temperatura | não dá por enquanto | Precisa de outro serviço de imagens; só a fonte de previsão foi autorizada |
| Alertas oficiais de tempo severo | não dá por enquanto | A fonte não traz os avisos do INMET |
| Detectar onde você está | fora de propósito | A cidade é a que você digita |
| Notícias, anúncios e conta Microsoft | fora de propósito | |

## Internet
Só com o app aberto, só para `open-meteo.com`, por HTTPS, sem cookies, conta nem identificador. Vão o nome digitado
na busca e a posição da cidade escolhida, arredondada em cerca de 1 km. Renova ao abrir e a cada meia hora. O serviço é gratuito para
uso não comercial e a licença (CC BY 4.0) pede o crédito, que fica no pé da tela.

Atalhos: F5 ou Ctrl+R (atualizar), Ctrl+F (procurar cidade), Esc.

Dados: `%APPDATA%\AppsLimpos\clima` (`dados.json` e a pasta `guardado`).
