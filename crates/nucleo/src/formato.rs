//! Os 13 formatos de campo do ERC-7730 v2 e os parâmetros de cada um.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::num::NonZeroU64;

use alloy_primitives::{Address, Selector, U256};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value};

use crate::{
    Erro, Texto, Valor,
    descritor::recusa,
    exibicao::Definicoes,
    mensagem::{ler_endereco, so_digitos},
};

/// Como mostrar o valor de um campo. Valor fixo já traz a constante no lugar; caminho fica como
/// está no descritor, até o que aponta para uma constante.
#[derive(Debug, Clone, PartialEq)]
pub enum Exibicao {
    Bruto,
    Endereco(NomeDeEndereco),
    EnderecoInteroperavel(NomeDeEndereco),
    /// Na moeda da rede.
    Quantia(Teto),
    QuantiaDeToken {
        /// Sem token, mostrar o número inteiro e avisar que o token é desconhecido.
        token: Option<Fonte<Address>>,
        /// Sem rede, vale a da transação.
        rede: Option<Fonte<NonZeroU64>>,
        /// Endereços que querem dizer a moeda da rede.
        nativos: Vec<Address>,
        teto: Teto,
    },
    SimboloDeToken {
        rede: Option<Fonte<NonZeroU64>>,
    },
    Nft {
        colecao: Fonte<Address>,
    },
    /// Chamada a um contrato dentro desta.
    Chamada {
        destino: Fonte<Address>,
        /// Sem seletor, valem os 4 primeiros bytes do valor.
        seletor: Option<Fonte<Selector>>,
        /// Vira o `@.value` da chamada interna.
        valor: Option<Fonte<U256>>,
        /// Vira o `@.from` da chamada interna.
        gastador: Option<Fonte<Address>>,
        rede: Option<Fonte<NonZeroU64>>,
    },
    Data(Codificacao),
    /// Em segundos.
    Duracao,
    Unidade {
        /// Sem símbolo, mostrar só o número.
        base: Option<Texto>,
        casas: u8,
        /// Trocar os zeros por prefixo, como em `36ks`.
        prefixo: bool,
    },
    /// Nome da lista em [`crate::Metadados::enumeracoes`].
    Enumeracao(String),
    Rede,
}

/// De onde vem um parâmetro.
#[derive(Debug, Clone, PartialEq)]
pub enum Fonte<T> {
    Fixo(T),
    Caminho(String),
    /// Procurar em [`crate::Metadados::mapas`] o valor que está no caminho `chave`. Os valores do
    /// mapa ainda não foram conferidos: quem procura precisa recusar o que não for um `T`.
    Mapa {
        nome: String,
        chave: String,
    },
}

/// A partir de `valor`, mostrar `mensagem` no lugar da quantia, com o símbolo se for de token. Sem
/// `mensagem`, o padrão usa "All" na moeda da rede e "Unlimited" em token.
#[derive(Debug, Clone, PartialEq)]
pub struct Teto {
    pub valor: Option<U256>,
    pub mensagem: Option<Texto>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NomeDeEndereco {
    pub tipos: Vec<TipoDeEndereco>,
    /// Únicos lugares em que o nome pode ser buscado, do preferido ao último. Vazio aceita qualquer um.
    pub fontes: Vec<String>,
    /// Endereços que querem dizer quem envia (`@.from`).
    pub remetentes: Vec<Address>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum TipoDeEndereco {
    #[serde(rename = "wallet")]
    Carteira,
    /// Conta controlada por chave, sem contrato.
    #[serde(rename = "eoa")]
    Pessoa,
    #[serde(rename = "contract")]
    Contrato,
    #[serde(rename = "token")]
    Token,
    #[serde(rename = "collection")]
    Colecao,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Codificacao {
    #[serde(rename = "timestamp")]
    Segundos,
    /// Número do bloco: a data é aproximada.
    #[serde(rename = "blockheight")]
    Bloco,
}

/// Parâmetros ainda não lidos: o que sobrar no fim é desconhecido.
struct Parametros<'a, 'b> {
    restantes: Map<String, Value>,
    leitor: &'a mut Definicoes<'b>,
    onde: String,
}

pub(crate) fn ler_exibicao(
    formato: &str,
    params: Map<String, Value>,
    leitor: &mut Definicoes<'_>,
    onde: &str,
) -> Result<Exibicao, Erro> {
    let mut p = Parametros {
        restantes: params,
        leitor,
        onde: format!("{onde}.params"),
    };
    let exibicao = match formato {
        "raw" => Exibicao::Bruto,
        "addressName" => Exibicao::Endereco(p.nome_de_endereco()?),
        "interoperableAddressName" => Exibicao::EnderecoInteroperavel(p.nome_de_endereco()?),
        "amount" => Exibicao::Quantia(p.teto()?),
        "tokenAmount" => Exibicao::QuantiaDeToken {
            token: p.fonte("token", endereco)?,
            rede: p.fonte("chainId", rede)?,
            nativos: p.enderecos("nativeCurrencyAddress")?,
            teto: p.teto()?,
        },
        "tokenTicker" => Exibicao::SimboloDeToken {
            rede: p.fonte("chainId", rede)?,
        },
        "nftName" => Exibicao::Nft {
            colecao: p
                .fonte("collection", endereco)?
                .ok_or_else(|| p.falta("collection"))?,
        },
        "calldata" => Exibicao::Chamada {
            destino: p
                .fonte("callee", endereco)?
                .ok_or_else(|| p.falta("callee"))?,
            seletor: p.fonte("selector", seletor)?,
            valor: p.fonte("amount", inteiro)?,
            gastador: p.fonte("spender", endereco)?,
            rede: p.fonte("chainId", rede)?,
        },
        "date" => Exibicao::Data(
            p.valor("encoding", nome)?
                .ok_or_else(|| p.falta("encoding"))?,
        ),
        "duration" => Exibicao::Duracao,
        "unit" => Exibicao::Unidade {
            base: p
                .valor("base", cru)?
                .ok_or_else(|| p.falta("base"))
                .map(|base| Texto::novo(&base).ok())?,
            casas: p.valor("decimals", numero)?.unwrap_or(0),
            prefixo: p.valor("prefix", booleano)?.unwrap_or(false),
        },
        "enum" => {
            let caminho = p.restantes.remove("$ref").ok_or_else(|| p.falta("$ref"))?;
            let nome = caminho
                .as_str()
                .and_then(|caminho| nome_em(caminho, "enums", &p.leitor.metadados.enumeracoes));
            Exibicao::Enumeracao(nome.ok_or_else(|| p.recusa("$ref", "lista inexistente"))?)
        }
        "chainId" => Exibicao::Rede,
        _ => return Err(recusa(&format!("{onde}.format"), "formato desconhecido")),
    };
    match p.restantes.keys().next() {
        Some(nome) => Err(p.recusa(nome, "campo desconhecido")),
        None => Ok(exibicao),
    }
}

impl Parametros<'_, '_> {
    fn recusa(&self, nome: &str, motivo: &'static str) -> Erro {
        recusa(&format!("{}.{nome}", self.onde), motivo)
    }

    fn falta(&self, nome: &str) -> Erro {
        self.recusa(nome, "campo ausente")
    }

    fn converter<T>(
        &mut self,
        nome: &str,
        valor: Value,
        ler: fn(Valor) -> Option<T>,
    ) -> Result<T, Erro> {
        let valor = Valor::try_from(valor).ok();
        let valor = valor.ok_or_else(|| self.recusa(nome, "valor fora do formato"))?;
        let valor = self.leitor.trocar_constante(valor);
        let valor = valor.map_err(|motivo| self.recusa(nome, motivo))?;
        ler(valor).ok_or_else(|| self.recusa(nome, "valor fora do formato"))
    }

    fn valor<T>(&mut self, nome: &str, ler: fn(Valor) -> Option<T>) -> Result<Option<T>, Erro> {
        let valor = self.restantes.remove(nome);
        valor
            .map(|valor| self.converter(nome, valor, ler))
            .transpose()
    }

    fn lista<T>(&mut self, nome: &str, ler: fn(Valor) -> Option<T>) -> Result<Vec<T>, Erro> {
        let valores = match self.restantes.remove(nome) {
            None => Vec::new(),
            Some(Value::Array(valores)) if !valores.is_empty() => valores,
            Some(_) => return Err(self.recusa(nome, "valor fora do formato")),
        };
        let numerados = valores.into_iter().enumerate();
        numerados
            .map(|(i, valor)| self.converter(&format!("{nome}[{i}]"), valor, ler))
            .collect()
    }

    /// O padrão aceita um endereço sozinho no lugar da lista.
    fn enderecos(&mut self, nome: &str) -> Result<Vec<Address>, Erro> {
        match self.restantes.get(nome) {
            Some(Value::String(_)) => Ok(self.valor(nome, endereco)?.into_iter().collect()),
            _ => self.lista(nome, endereco),
        }
    }

    /// `nome` traz o valor ou o mapa; `nomePath`, o caminho. Os dois juntos não dizem qual vale.
    fn fonte<T>(
        &mut self,
        nome: &str,
        ler: fn(Valor) -> Option<T>,
    ) -> Result<Option<Fonte<T>>, Erro> {
        let com_caminho = format!("{nome}Path");
        let caminho = self.restantes.remove(&com_caminho);
        match (self.restantes.remove(nome), caminho) {
            (None, None) => Ok(None),
            (None, Some(Value::String(caminho))) => Ok(Some(Fonte::Caminho(caminho))),
            (None, Some(_)) => Err(self.recusa(&com_caminho, "valor fora do formato")),
            (Some(Value::Object(mapa)), None) => {
                let campo = |chave| mapa.get(chave).and_then(Value::as_str);
                let (Some(caminho), Some(chave), 2) = (campo("map"), campo("keyPath"), mapa.len())
                else {
                    return Err(self.recusa(nome, "mapa precisa só de `map` e `keyPath`"));
                };
                let mapa = nome_em(caminho, "maps", &self.leitor.metadados.mapas);
                Ok(Some(Fonte::Mapa {
                    nome: mapa.ok_or_else(|| self.recusa(nome, "mapa inexistente"))?,
                    chave: chave.into(),
                }))
            }
            (Some(valor), None) => self.converter(nome, valor, ler).map(Fonte::Fixo).map(Some),
            (Some(_), Some(_)) => {
                Err(self.recusa(&com_caminho, "não cabe junto de valor fixo ou mapa"))
            }
        }
    }

    fn teto(&mut self) -> Result<Teto, Erro> {
        Ok(Teto {
            valor: self.valor("threshold", inteiro)?,
            mensagem: self.valor("message", texto)?,
        })
    }

    fn nome_de_endereco(&mut self) -> Result<NomeDeEndereco, Erro> {
        Ok(NomeDeEndereco {
            tipos: self.lista("types", nome)?,
            fontes: self.lista("sources", cru)?,
            remetentes: self.enderecos("senderAddress")?,
        })
    }
}

pub(crate) fn nome_em<T>(
    caminho: &str,
    parte: &str,
    itens: &BTreeMap<String, T>,
) -> Option<String> {
    let nome = caminho.strip_prefix("$.metadata.")?.strip_prefix(parte)?;
    let nome = nome.strip_prefix('.')?;
    itens.contains_key(nome).then(|| nome.into())
}

fn cru(valor: Valor) -> Option<String> {
    match valor {
        Valor::Texto(texto) => Some(texto),
        _ => None,
    }
}

fn texto(valor: Valor) -> Option<Texto> {
    Texto::novo(&cru(valor)?).ok()
}

fn nome<T: DeserializeOwned>(valor: Valor) -> Option<T> {
    serde_json::from_value(Value::String(cru(valor)?)).ok()
}

fn endereco(valor: Valor) -> Option<Address> {
    ler_endereco(&cru(valor)?)
}

fn seletor(valor: Valor) -> Option<Selector> {
    let texto = cru(valor)?;
    texto.starts_with("0x").then(|| texto.parse().ok())?
}

/// Aceita número, texto decimal e texto hexadecimal com `0x`.
fn inteiro(valor: Valor) -> Option<U256> {
    let texto = match valor {
        Valor::Inteiro(numero) => numero.to_string(),
        outro => cru(outro)?,
    };
    match texto.strip_prefix("0x") {
        Some(digitos) if so_digitos(digitos, 16) => U256::from_str_radix(digitos, 16).ok(),
        None if so_digitos(&texto, 10) => U256::from_str_radix(&texto, 10).ok(),
        _ => None,
    }
}

fn numero<T: TryFrom<i128>>(valor: Valor) -> Option<T> {
    match valor {
        Valor::Inteiro(numero) => numero.try_into().ok(),
        _ => None,
    }
}

fn rede(valor: Valor) -> Option<NonZeroU64> {
    NonZeroU64::new(numero(valor)?)
}

fn booleano(valor: Valor) -> Option<bool> {
    match valor {
        Valor::Booleano(booleano) => Some(booleano),
        _ => None,
    }
}
