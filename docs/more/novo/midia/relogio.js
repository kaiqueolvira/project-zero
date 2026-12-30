// Marca o passo da gravação: fora da tela, o navegador atrasa os relógios da página, mas não os daqui.
let t = 0; onmessage = e => { clearInterval(t); if (e.data) t = setInterval(() => postMessage(0), e.data); };
