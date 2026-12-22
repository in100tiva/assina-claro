# Modelo de ameaças

Versão inicial. Todo PR que cria entrada de dados, conexão ou permissão atualiza este arquivo. Método para privacidade: [LINDDUN](https://linddun.org/).

| Ameaça | Defesa planejada | Issues |
|---|---|---|
| Golpista esconde a ação em chamada aninhada | Abrir as chamadas e falhar de forma visível no limite | [#16](https://github.com/in100tiva/assina-claro/issues/16) |
| Símbolo de token com HTML ou caractere invisível | Filtrar e inserir sempre como texto | [#12](https://github.com/in100tiva/assina-claro/issues/12), [#21](https://github.com/in100tiva/assina-claro/issues/21) |
| Descritor falso ou alterado | Fixar o registro por commit e revisar o diff | [#10](https://github.com/in100tiva/assina-claro/issues/10) |
| Provedor descobre o contrato consultado | Índice embutido e zero requisição | [#10](https://github.com/in100tiva/assina-claro/issues/10), [#21](https://github.com/in100tiva/assina-claro/issues/21) |
| Binário trocado | Atestação de procedência | [#2](https://github.com/in100tiva/assina-claro/issues/2), [#24](https://github.com/in100tiva/assina-claro/issues/24) |
| Dependência vulnerável ou maliciosa | Reprovar no CI alerta conhecido, licença e fonte não aprovadas; Actions fixadas por SHA | [#2](https://github.com/in100tiva/assina-claro/issues/2) |
| Entrada enorme trava o programa | Recusar acima de 128 KiB, ou de 1 MiB em descritor, antes de processar | [#4](https://github.com/in100tiva/assina-claro/issues/4) |
| Conteúdo da entrada vai parar em log ou erro | O erro guarda tamanho, posição e no máximo um caractere, mais o caminho do campo em mensagens EIP-712 e descritores; o `Debug` dos dados e do texto mostra só o tamanho | [#4](https://github.com/in100tiva/assina-claro/issues/4) |
| Dados escondidos depois ou no meio dos argumentos | Recodificar e recusar o que não bater byte a byte | [#5](https://github.com/in100tiva/assina-claro/issues/5) |
| Função errada por seletor repetido | A confiança da assinatura acompanha a leitura; achada só pelo seletor nunca é certeza | [#5](https://github.com/in100tiva/assina-claro/issues/5) |
| Transação assinada colada por engano | Ler a assinatura só para conferir o formato e descartar; nunca exibir nem guardar | [#6](https://github.com/in100tiva/assina-claro/issues/6) |
| Rede errada na leitura da transação legada | Separar assinada de não assinada pelo EIP-155 antes de ler a rede | [#6](https://github.com/in100tiva/assina-claro/issues/6) |
| Campo mostrado que não entra no hash assinado | Recusar campo extra, chave repetida e domínio diferente do declarado | [#7](https://github.com/in100tiva/assina-claro/issues/7) |
| Assinatura que vale em qualquer rede ou contrato | Alertar quando o domínio não diz a rede ou o contrato | [#7](https://github.com/in100tiva/assina-claro/issues/7) |
| Entrada maliciosa trava ou derruba o programa | Fuzzing das três leituras em cada PR e toda semana; caso de falha vira teste | [#8](https://github.com/in100tiva/assina-claro/issues/8) |
| Falha explorável exposta pelo log do CI | O log informa só o alvo; a entrada fica fora dele | [#8](https://github.com/in100tiva/assina-claro/issues/8) |
| Descritor com erro muda a leitura sem aviso | Recusar versão não suportada, campo desconhecido, chave repetida, `null` e número arredondado, dizendo o campo | [#33](https://github.com/in100tiva/assina-claro/issues/33) |
| Campo some da explicação porque o descritor aponta para algo que não existe | Recusar referência a definição que não existe, campo sem origem e função descrita duas vezes | [#34](https://github.com/in100tiva/assina-claro/issues/34) |
| Descritor pequeno que vira gigabytes ao copiar definições e constantes | Limitar a 1 MiB o total copiado pelas referências e constantes | [#34](https://github.com/in100tiva/assina-claro/issues/34) |
| Valor mostrado do jeito errado por formato ou parâmetro inválido | Recusar formato, parâmetro, constante, lista ou mapa que não existe, e campo visível sem formato | [#9](https://github.com/in100tiva/assina-claro/issues/9) |

## O que não prometemos

Quem hospeda a página vê o IP de quem a abre. A ferramenta explica a transação; não garante que o contrato seja honesto.
