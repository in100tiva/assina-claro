# Como contribuir

1. Escolha uma issue sem responsável e com as dependências fechadas. As marcadas com `good first issue` são as melhores para começar.
2. Comente na issue que vai trabalhar nela.
3. Crie um branch e abra um PR com `Closes #número`.

## Regras do PR

- **Uma issue, um PR, até 500 linhas adicionadas.** O CI confere. Lockfiles e arquivos em `fixtures/`, `snapshots/` e `gerado/` não contam.
- Passou do limite? Divida em partes que funcionem sozinhas.
- Commits no padrão [Conventional Commits](https://www.conventionalcommits.org/pt-br/v1.0.0/).
- Lógica nova vem com teste, inclusive do caso que deve falhar.
- Dependência nova vem com a justificativa no PR; licença fora do `deny.toml` precisa ser justificada e incluída no mesmo PR.
- Decisão difícil de desfazer vira ADR em `docs/adr/`.

## Antes de abrir o PR

É preciso ter o [cargo-nextest](https://nexte.st/), o [cargo-deny](https://embarkstudios.github.io/cargo-deny/) e um compilador C++ (usado pelos alvos de fuzzing) instalados. Rode os mesmos comandos do CI (o fuzzing está no `README.md`):

```sh
cargo deny --locked --all-features check -D index-failure
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked -p nucleo --target riscv32imac-unknown-none-elf
cargo nextest run --locked --workspace
```

O CI também confere os workflows com o [zizmor](https://docs.zizmor.sh/).

## Dados e privacidade

Nunca envie chave privada, frase de recuperação, certificado, CPF ou carteira pessoal em issue, PR ou teste. Use dados fictícios.

Para casos de teste em `fixtures/`, siga a regra de privacidade em [fixtures/README.md](fixtures/README.md).

Seu nome e e-mail do Git ficam públicos em cada commit. O GitHub oferece um e-mail `noreply` nas configurações da conta.
