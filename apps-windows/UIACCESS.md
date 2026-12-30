# uiAccess: o que é, como ligar e por que está desligado

Lupa, Narrador, Teclado Virtual e Acesso de Voz do Windows funcionam por cima de janelas de
administrador porque a Microsoft assina esses programas e eles pedem `uiAccess` no manifesto.
Os nossos sabem pedir o mesmo, mas o Windows só aceita com três condições juntas:

1. o programa pede `uiAccess="true"` no manifesto;
2. o executável está assinado por um certificado em que este computador confia;
3. ele está numa pasta protegida, como `C:\Program Files`.

Sem as três, o Windows **não abre** o programa. Por isso a opção fica desligada na instalação normal.

## Ligar o item 1

```powershell
$env:APPS_UIACCESS = '1'; cargo build --release --offline -j 3 -p lupa -p narrador -p teclado-virtual -p acesso-voz; Remove-Item Env:APPS_UIACCESS
```

Compile de novo sem a variável antes de usar `tools/instalar.ps1`: ele instala na pasta do usuário,
onde a versão com `uiAccess` não abre.

## O que depende de você

- **Certificado de assinatura.** Um comprado de uma autoridade conhecida, ou um criado por você e marcado
  como confiável neste computador. A segunda opção é de graça, mas passa a aceitar qualquer programa
  assinado com aquela chave: é uma mudança na segurança do Windows. Nada disso foi criado nem instalado.
- **Pasta protegida.** Copiar para `C:\Program Files` pede administrador.

## O que nem assim funciona

A tela de bloqueio e a pergunta do Controle de Conta de Usuário ficam numa área separada, em que só
entram programas registrados no próprio Windows. `uiAccess` não muda isso.
