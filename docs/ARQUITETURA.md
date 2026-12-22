# Arquitetura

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

## Dados

Os descritores são um retrato fixado por commit do registro oficial, indexado por rede, contrato e função. Não há banco nem dado de usuário armazenado.

## Princípios

1. **Núcleo puro, bordas finas:** regra de negócio não acessa rede, disco nem tela.
2. **Entrada hostil:** tudo que vem de fora é validado em tipos estritos.
3. **Falha visível:** sem dado ou recurso combinado, o programa para e explica.
4. **Reprodutível:** a mesma entrada e a mesma versão geram o mesmo resultado.
5. **Privacidade por padrão:** sem conta, telemetria ou analytics.

## Invariantes

1. Nada que a pessoa cola sai do aparelho.
2. Contrato desconhecido nunca é apresentado como seguro.
3. Todo campo não explicado aparece na leitura.
4. Uma chamada interna perigosa define o risco da transação inteira.

## Referências

- [ERC-2612](https://eips.ethereum.org/EIPS/eip-2612): permit
- [EIP-712](https://eips.ethereum.org/EIPS/eip-712): mensagens estruturadas
- [EIP-7702](https://eips.ethereum.org/EIPS/eip-7702): delegação de conta
- [ERC-7730](https://eips.ethereum.org/EIPS/eip-7730): Clear Signing (Draft)
- [Alloy](https://github.com/alloy-rs/alloy): biblioteca Ethereum em Rust
- [clearsig, da Cyfrin](https://github.com/Cyfrin/clearsig)
- [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
- [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz)
- [LINDDUN](https://linddun.org/): modelagem de ameaças de privacidade
- [cargo-nextest](https://github.com/nextest-rs/nextest)
- [OpenZeppelin Contracts](https://docs.openzeppelin.com/contracts/5.x/)
- [Permit2, da Uniswap](https://github.com/Uniswap/permit2)
- [proptest](https://github.com/proptest-rs/proptest)
- [Registro oficial de descritores ERC-7730](https://github.com/ethereum/clear-signing-erc7730-registry)
- [Reth, da Paradigm](https://github.com/paradigmxyz/reth): nó Ethereum em Rust, referência de organização de workspace
- [Safe](https://github.com/safe-fndn/safe-smart-account): multisig
- [OWASP Smart Contract Security](https://scs.owasp.org/)
- [SLSA](https://slsa.dev/): integridade da cadeia de build
- [Sourcify](https://docs.sourcify.dev/): contratos verificados
- [Is Your Wallet Snitching On You?](https://arxiv.org/abs/2306.08170): vazamento de endereços
- [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen)
