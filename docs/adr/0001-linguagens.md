# ADR 0001: linguagens

- **Data:** 2026-12-22
- **Estado:** aceita

## Contexto

O projeto precisa de segurança de memória, bibliotecas Ethereum maduras e execução no aparelho do usuário. Rust e Go eram as opções preferidas.

## Decisão

| Parte | Escolha | Motivo |
|---|---|---|
| Núcleo, CLI e WebAssembly | Rust + Alloy | Mesma lógica no terminal e no navegador, com segurança de memória |
| Descrição dos contratos | ERC-7730 | Padrão aberto da indústria, com registro público |
| Página | HTML, CSS e WASM | Sem servidor e com pouca dependência |

Rust foi escolhido no lugar de Go porque cobre os três projetos da série com um só ecossistema: Alloy, WebAssembly e ferramentas de ZK. Go continua sendo boa opção para serviços de rede, que este projeto não tem.

## Consequências

- Uma linguagem principal para aprender e revisar.
- Compilação mais lenta e curva inicial maior que em Go.
