# Assina Claro

> **Estado:** em construção. A leitura de transações ainda não funciona.

Muita gente perde fundos porque assina uma transação que não consegue ler. O Assina Claro transforma os dados da transação em uma frase clara e destaca os riscos.

**English:** Paste an Ethereum transaction or typed message and read, in plain Portuguese or English, what it does before you sign. Everything runs on your device.

## Tecnologia

| Parte | Escolha | Motivo |
|---|---|---|
| Núcleo, CLI e WebAssembly | Rust + Alloy | Mesma lógica no terminal e no navegador, com segurança de memória |
| Descrição dos contratos | ERC-7730 | Padrão aberto da indústria, com registro público |
| Página | HTML, CSS e WASM | Sem servidor e com pouca dependência |

## Como funciona

```mermaid
flowchart LR
  A[Transação ou EIP-712] --> B[Leitura estrita]
  B --> C[Decodificador ABI]
  D[(Descritores ERC-7730 embutidos)] --> E[Intenção]
  C --> E
  E --> F[Regras de risco]
  F --> G[CLI]
  F --> H[Página via WASM]
```

Leia também: [arquitetura](docs/ARQUITETURA.md) · [modelo de ameaças](docs/MODELO-DE-AMEACAS.md) · [como contribuir](CONTRIBUTING.md) · [segurança](SECURITY.md)

## Fuzzing

O CI envia entradas aleatórias às três leituras: `calldata`, `transacao` e `mensagem`. São 20 segundos por alvo em cada PR e 30 minutos toda semana. O log é público, então o CI diz só qual alvo falhou, nunca a entrada. Para reproduzir, rode esse alvo no seu computador:

```sh
cargo install --locked cargo-fuzz@0.13.2
mkdir -p fuzz/corpus/calldata
cargo fuzz run -s none calldata fuzz/corpus/calldata fixtures/fuzz/calldata -- -timeout=5 -max_len=133120 -max_total_time=1800
```

A busca é aleatória: pode levar mais ou menos tempo que no CI para achar a mesma falha.

1. A entrada que falhou fica em `fuzz/artifacts/calldata/`. Para repetir só ela: `cargo fuzz run -s none calldata fuzz/artifacts/calldata/<arquivo> -- -timeout=5`. Se a pasta estiver vazia, a pilha estourou antes de gravar: repita a busca com `RUSTC_BOOTSTRAP=1` na frente e sem `-s none`.
2. **Não publique a entrada nem abra issue.** Relate pelo canal privado de [segurança](SECURITY.md).
3. Com a correção, copie o arquivo para `fixtures/fuzz/calldata/`, com um nome que diga o que falhava. `cargo nextest run -p fuzz` passa a conferir esse caso para sempre.

## Limites

Quem hospeda a página vê o IP de quem a abre. A ferramenta explica a transação; não garante que o contrato seja honesto.

## Roteiro

São 26 etapas. Cada issue vira um PR de até 500 linhas.

### 1. Fundação

- [#1](https://github.com/in100tiva/assina-claro/issues/1) Criar o workspace Rust e o CI
- [#2](https://github.com/in100tiva/assina-claro/issues/2) Proteger a cadeia de dependências
- [#3](https://github.com/in100tiva/assina-claro/issues/3) Montar o acervo de transações de teste

### 2. Decodificador

- [#4](https://github.com/in100tiva/assina-claro/issues/4) Modelar os tipos do domínio
- [#5](https://github.com/in100tiva/assina-claro/issues/5) Decodificar calldata pela ABI
- [#6](https://github.com/in100tiva/assina-claro/issues/6) Ler transações brutas serializadas
- [#7](https://github.com/in100tiva/assina-claro/issues/7) Ler e validar mensagens EIP-712
- [#8](https://github.com/in100tiva/assina-claro/issues/8) Fazer fuzzing das entradas

### 3. Clear Signing

- [#33](https://github.com/in100tiva/assina-claro/issues/33) Ler contexto e metadados de descritores ERC-7730 v2
- [#34](https://github.com/in100tiva/assina-claro/issues/34) Ler funções, campos e referências de descritores ERC-7730 v2
- [#9](https://github.com/in100tiva/assina-claro/issues/9) Ler descritores ERC-7730 v2
- [#10](https://github.com/in100tiva/assina-claro/issues/10) Embutir o índice de descritores sem rede
- [#11](https://github.com/in100tiva/assina-claro/issues/11) Interpretar os caminhos dos campos
- [#12](https://github.com/in100tiva/assina-claro/issues/12) Formatar valores, datas e endereços
- [#13](https://github.com/in100tiva/assina-claro/issues/13) Escrever as frases em português e inglês

### 4. Riscos

- [#14](https://github.com/in100tiva/assina-claro/issues/14) Alertar sobre autorizações amplas
- [#15](https://github.com/in100tiva/assina-claro/issues/15) Alertar sobre Permit e Permit2
- [#16](https://github.com/in100tiva/assina-claro/issues/16) Abrir chamadas aninhadas e delegações
- [#17](https://github.com/in100tiva/assina-claro/issues/17) Definir o nível de confiança da leitura

### 5. Uso

- [#18](https://github.com/in100tiva/assina-claro/issues/18) Entregar a linha de comando
- [#19](https://github.com/in100tiva/assina-claro/issues/19) Compilar o núcleo para WebAssembly
- [#20](https://github.com/in100tiva/assina-claro/issues/20) Criar a página de leitura
- [#21](https://github.com/in100tiva/assina-claro/issues/21) Provar acessibilidade e zero tráfego

### 6. Comunidade

- [#22](https://github.com/in100tiva/assina-claro/issues/22) Enviar o primeiro descritor ao registro oficial
- [#23](https://github.com/in100tiva/assina-claro/issues/23) Preparar o guia para novos contribuidores
- [#24](https://github.com/in100tiva/assina-claro/issues/24) Publicar a versão 0.1 verificável

## Licença

[Apache-2.0](LICENSE)
