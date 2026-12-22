# 00 · Regras clean-room

Leia antes de escrever qualquer linha. Se houver dúvida, a resposta é **não use a fonte e pergunte**.
Este documento é um processo de engenharia, não parecer jurídico. Antes da primeira publicação, consulte um advogado de propriedade intelectual.

## 1. O que o projeto é

Uma implementação **independente** de interfaces compatíveis com programas Win32. Reproduzimos *comportamento necessário para compatibilidade*. Não reproduzimos código, textos, ícones, sons, fontes, papéis de parede, marcas nem a aparência do Windows.

O nome público não pode conter "Windows", que é marca da Microsoft. O codinome provisório é **Basculante**.

## 2. Fontes

| Fonte | Pode? | Observação |
|---|---|---|
| Documentação pública (Microsoft Learn) | Sim | Leia e descreva com suas palavras. Não cole trechos |
| Microsoft Open Specifications (`[MS-*]`) | Sim | Cite o documento e a seção. Confira a cobertura de patentes de cada um |
| Padrões abertos (UEFI, ACPI, USB, PCI, RFCs, Unicode) | Sim | Cite a versão |
| Teste caixa-preta: chamar a API e observar | Sim | **Método preferido.** O teste entra no repositório |
| Metadados `win32metadata` e crate `windows-sys` | Sim | Mantenha os avisos de licença |
| Livros e artigos publicados | Sim | Fatos, não trechos nem listagens |
| Código oficialmente aberto pela Microsoft | Não como base | Só metadados de interface, citados acima |
| Wine, ReactOS e outras reimplementações do Windows | **Não** | Nem copiar, nem consultar o código. O projeto não se baseia em nenhuma delas. A referência é sempre a documentação pública e o Windows real |
| Cabeçalhos do SDK/WDK | Não copiar | Gere as definições a partir dos metadados abertos |
| Descompilação ou desmontagem (REA, Ghidra, IDA) | **Bloqueado por padrão** | Só com a exceção da seção 4 |
| Símbolos PDB e nomes internos | Não | Só nomes publicamente documentados |
| Código vazado do Windows | **Nunca** | Quem já leu não contribui na área afetada |

## 3. Papéis

- **Analista:** consulta fontes, faz experimentos e escreve a spec. Não implementa o componente que analisou por exceção da seção 4.
- **Revisor:** aprova a spec e procura vazamento de código ou de nome interno.
- **Implementador:** trabalha só com spec aprovada, testes e fontes liberadas.

Quando a spec usa apenas fontes "Sim", a mesma pessoa pode fazer os três papéis, porque ninguém viu material protegido. A separação passa a ser **obrigatória** quando a exceção da seção 4 é usada.

## 4. Exceção: análise de binário

Só quando a documentação e o teste caixa-preta não bastarem para interoperar. Exige, nesta ordem:

1. Registro em `specs/<ID>/EXCECAO.md` com a pergunta exata e o que já foi tentado.
2. Orientação jurídica, já que a licença do Windows restringe engenharia reversa.
3. Analista separado, em máquina ou pasta separada. A saída do descompilador **nunca** entra neste repositório.
4. Resposta escrita só como comportamento: entradas, saídas, erros e formatos.
5. Aprovação do revisor antes de o implementador ler.

## 5. Uso de IA

- Uma sessão que viu saída de descompilador está **contaminada** para aquele componente. Não implementa, não revisa a implementação e não pode ser retomada ou bifurcada para isso.
- A sessão de implementação começa do zero, recebendo apenas a spec aprovada e os testes.
- Nunca peça "o código do Windows para X". Peça a implementação da spec `<ID>`.
- Modelos podem ter visto código vazado no treino. Nomes internos não documentados ou estrutura suspeita no resultado são motivo para descartar e refazer.
- Registre no commit que houve IA e qual spec foi usada.

## 6. Checklist de todo PR

- [ ] Aponta para uma spec aprovada.
- [ ] Lista todas as fontes consultadas.
- [ ] Não contém código, comentários ou nomes internos de terceiros.
- [ ] Nenhuma dependência nova com licença copyleft (GPL, LGPL, MPL).
- [ ] Não contém arte, sons, fontes ou textos da Microsoft.
- [ ] Inclui testes, com resultado de referência observado no Windows quando for o caso.
- [ ] O autor declara não ter lido código vazado nem descompilado do componente.
