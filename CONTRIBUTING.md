# Como contribuir

1. Escolha uma issue sem responsável e com as dependências fechadas. As marcadas com `good first issue` são as melhores para começar.
2. Comente na issue que vai trabalhar nela.
3. Crie um branch e abra um PR com `Closes #número`.

## Regras do PR

- **Uma issue, um PR, até 500 linhas adicionadas.** O CI confere. Lockfiles e arquivos em `fixtures/`, `snapshots/` e `gerado/` não contam.
- Passou do limite? Divida em partes que funcionem sozinhas.
- Commits no padrão [Conventional Commits](https://www.conventionalcommits.org/pt-br/v1.0.0/).
- Lógica nova vem com teste, inclusive do caso que deve falhar.
- Dependência nova vem com a justificativa no PR.
- Decisão difícil de desfazer vira ADR em `docs/adr/`.

## Antes de abrir o PR

É preciso ter o [cargo-nextest](https://nexte.st/) instalado. Rode os mesmos comandos do CI:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked -p nucleo --target riscv32imac-unknown-none-elf
cargo nextest run --locked --workspace
```

## Dados e privacidade

Nunca envie chave privada, frase de recuperação, certificado, CPF ou carteira pessoal em issue, PR ou teste. Use dados fictícios.

Seu nome e e-mail do Git ficam públicos em cada commit. O GitHub oferece um e-mail `noreply` nas configurações da conta.
