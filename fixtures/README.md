# Acervo de transações de teste

Estes arquivos JSON reúnem casos públicos para comparar com a saída do decodificador do núcleo.

## Como adicionar um caso

1. Crie o arquivo em `fixtures/chamadas/<nome>.json` ou `fixtures/mensagens/<nome>.json` (JSON indentado com 2 espaços).
2. Rode `cargo nextest run -p nucleo`. Nenhum código Rust precisa ser alterado.

## Formato de chamadas (`fixtures/chamadas/`)

- `descricao`: frase curta em português.
- `origem.url`: endereço `https://` da fonte do contrato ou especificação.
- `origem.nota`: de onde vem a função e quais dados são fictícios.
- `rede`: identificador numérico da rede (> 0).
- `destino`: endereço do contrato com checksum EIP-55.
- `valor`: valor enviado em wei, como texto decimal não negativo.
- `calldata`: bytes em hex minúsculo com prefixo `0x` (seletor de 4 bytes + múltiplos de 32 bytes).
- `leitura.funcao`: assinatura canônica da função (ex.: `transfer(address,uint256)`).
- `leitura.argumentos`: lista com os argumentos esperados.

### Como escrever `argumentos`

- Inteiros como texto decimal (ex.: `"25000000"`).
- Endereços com checksum EIP-55.
- Booleanos como `true` ou `false`.
- Bytes em hex minúsculo com `0x`.
- Arrays e tuplas como arrays JSON.

## Formato de mensagens (`fixtures/mensagens/`)

- `descricao`, `origem.url` e `origem.nota`: mesmas regras das chamadas.
- `mensagem`: objeto EIP-712 completo (`types`, `primaryType`, `domain`, `message`).
- `leitura.tipo_primario`: igual a `mensagem.primaryType` e declarado em `mensagem.types`.
- `leitura.hash`: hash final assinado pela carteira (32 bytes, hex minúsculo com `0x`).

## Formato de recusas (`fixtures/recusas/eip712.json`)

Lista JSON em que cada item é `[campo, trocas]`.
Cada entrada de `trocas` é um ponteiro JSON aplicado à `mensagem` de `fixtures/mensagens/eip712-mail.json`, e `null` remove o campo.
A leitura de cada caso deve ser recusada citando `campo`.

## Descritores ERC-7730 (`fixtures/descritores/`)

Vinte descritores copiados sem alteração do [registro oficial](https://github.com/ethereum/clear-signing-erc7730-registry), no commit `97e600571eaee44b0cd06ef11ca483967e34143e`, sob licença [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
O nome do arquivo é a pasta de origem seguida do nome original, em minúsculas e sem o prefixo do tipo.

## Formato de recusas de descritor (`fixtures/recusas/erc7730.json`)

Cada item muda um descritor da amostra e tem de ser recusado:

- `arquivo`: nome em `fixtures/descritores/`.
- `em`: ponteiro JSON do campo que muda.
- `valor`: o que entra no lugar; sem `valor`, o campo é removido.
- `erro`: campo e motivo que a recusa precisa informar.

## Casos de fuzzing (`fixtures/fuzz/<alvo>/`)

Reúne as sementes e as entradas que já derrubaram o núcleo em `calldata`, `transacao` e `mensagem`, sem extensão no nome. Em `calldata`, a primeira linha é a assinatura da função e o resto são os argumentos sem os 4 bytes do seletor.

## Privacidade

Contratos conhecidos (USDC, DAI, WETH, Uniswap, BAYC, OpenSea, Permit2) são reais.
Endereços de pessoas são sempre fictícios (`0x1111…`, `0x2222…`) ou do exemplo oficial da EIP-712.
Hashes de transações reais não entram no acervo porque permitem rastrear a carteira da pessoa na rede.

## Formatos de campo (`fixtures/formatos/erc7730.json`)

Um descritor inventado e os casos aplicados nele. Cada caso troca o campo `fields[0]` por `campo` e
compara o resultado com `lido`: a origem e o formato, ou a mensagem de recusa.
