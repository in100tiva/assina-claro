//! Descritores ERC-7730 v2. O padrão ainda é rascunho: os nomes e a estrutura dele ficam só
//! aqui, em `exibicao.rs` e em `formato.rs`, e o resto do núcleo usa os tipos públicos dos três.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::num::NonZeroU64;

use alloy_primitives::{Address, B256};
use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, Error as _},
};
use serde_json::Value;

use crate::{
    Erro, Texto,
    exibicao::{ExibicaoExterna, Formato, ler_formatos},
    mensagem::{ler_endereco, tem_chave_repetida},
};

/// O maior descritor do registro oficial tem 241 KB.
pub const LIMITE_DESCRITOR: usize = 1024 * 1024;

/// Onde o descritor vale, o que ele diz sobre o contrato e como explica cada função ou mensagem.
#[derive(Debug, Clone, PartialEq)]
pub struct Descritor {
    pub contexto: Contexto,
    pub metadados: Metadados,
    /// A chave é a função com o nome dos parâmetros ou o `encodeType` da mensagem.
    pub formatos: BTreeMap<String, Formato>,
}

/// Onde o descritor vale. Quem usa confere tudo o que estiver preenchido; contexto vazio descreve
/// um padrão inteiro, como o ERC-721, e não prova qual é o contrato.
#[derive(Debug, Clone, PartialEq)]
pub enum Contexto {
    Contrato(Contrato),
    Mensagem(ContextoDeMensagem),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contrato {
    #[serde(rename = "deployments")]
    pub implantacoes: Option<Vec<Implantacao>>,
    #[serde(rename = "factory")]
    pub fabrica: Option<Fabrica>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fabrica {
    #[serde(rename = "deployments")]
    pub implantacoes: Vec<Implantacao>,
    #[serde(rename = "deployEvent")]
    pub evento: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextoDeMensagem {
    #[serde(rename = "deployments")]
    pub implantacoes: Option<Vec<Implantacao>>,
    #[serde(rename = "domain", default)]
    pub dominio: Dominio,
    #[serde(rename = "domainSeparator")]
    pub separador: Option<B256>,
}

/// Valores que o domínio da mensagem precisa ter.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dominio {
    #[serde(rename = "name")]
    pub nome: Option<String>,
    #[serde(rename = "version")]
    pub versao: Option<String>,
    #[serde(rename = "chainId")]
    pub rede: Option<NonZeroU64>,
    #[serde(
        rename = "verifyingContract",
        default,
        deserialize_with = "talvez_endereco"
    )]
    pub contrato: Option<Address>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Implantacao {
    #[serde(rename = "chainId")]
    pub rede: NonZeroU64,
    #[serde(rename = "address", deserialize_with = "endereco")]
    pub endereco: Address,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadados {
    #[serde(rename = "owner")]
    pub dono: Option<Texto>,
    #[serde(rename = "contractName")]
    pub contrato: Option<Texto>,
    #[serde(rename = "info")]
    _informacao: Option<Informacao>,
    pub token: Option<Token>,
    #[serde(rename = "constants", default)]
    pub constantes: BTreeMap<String, Valor>,
    #[serde(rename = "enums", default)]
    pub enumeracoes: BTreeMap<String, BTreeMap<String, Texto>>,
    #[serde(rename = "maps", default)]
    pub mapas: BTreeMap<String, Mapa>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Informacao {
    #[serde(rename = "url")]
    _url: String,
    #[serde(rename = "deploymentDate")]
    _data: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Token {
    #[serde(rename = "name")]
    pub nome: Texto,
    #[serde(rename = "ticker")]
    pub simbolo: Texto,
    #[serde(rename = "decimals")]
    pub casas: u8,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapa {
    #[serde(rename = "$keyType")]
    pub tipo_da_chave: Option<String>,
    #[serde(rename = "values", default)]
    pub valores: BTreeMap<String, Valor>,
}

/// Constante escrita no descritor.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "Value")]
pub enum Valor {
    Texto(String),
    Inteiro(i128),
    Booleano(bool),
}

impl TryFrom<Value> for Valor {
    type Error = &'static str;

    fn try_from(valor: Value) -> Result<Self, Self::Error> {
        match valor {
            Value::String(texto) => Ok(Self::Texto(texto)),
            Value::Bool(booleano) => Ok(Self::Booleano(booleano)),
            Value::Number(numero) => numero.as_i128().map(Self::Inteiro).ok_or("número"),
            _ => Err("constante"),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Externo {
    #[serde(rename = "$schema")]
    _schema: String,
    #[serde(rename = "$comment")]
    _comentario: Option<String>,
    context: ContextoExterno,
    #[serde(default)]
    metadata: Metadados,
    display: ExibicaoExterna,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContextoExterno {
    #[serde(rename = "$id")]
    _id: Option<String>,
    contract: Option<Contrato>,
    eip712: Option<ContextoDeMensagem>,
}

/// Lê um descritor ERC-7730 v2 completo e recusa o que não segue o formato, dizendo o campo.
pub fn ler_descritor(json: &str) -> Result<Descritor, Erro> {
    if json.len() > LIMITE_DESCRITOR {
        return Err(Erro::EntradaGrande {
            bytes: json.len(),
            limite: LIMITE_DESCRITOR,
        });
    }
    let raiz: Value = serde_json::from_str(json).map_err(|erro| Erro::JsonInvalido {
        linha: erro.line(),
        coluna: erro.column(),
    })?;
    if tem_chave_repetida(json, &raiz) {
        return Err(recusa("descritor", "chave repetida"));
    }
    if !raiz["$schema"].as_str().is_some_and(versao_suportada) {
        return Err(recusa("$schema", "só a versão 2 do ERC-7730 é suportada"));
    }
    if raiz.get("includes").is_some() {
        return Err(recusa("includes", "falta juntar o arquivo incluído"));
    }
    conferir_valores(&raiz, false).map_err(|(onde, motivo)| recusa(&onde, motivo))?;
    let externo: Externo = ler(raiz, "")?;
    let contexto = match (externo.context.contract, externo.context.eip712) {
        (Some(contrato), None) => Contexto::Contrato(contrato),
        (None, Some(mensagem)) => Contexto::Mensagem(mensagem),
        _ => return Err(recusa("context", "aceita só um: `contract` ou `eip712`")),
    };
    let de_contrato = matches!(contexto, Contexto::Contrato(_));
    Ok(Descritor {
        contexto,
        formatos: ler_formatos(externo.display, &externo.metadata, de_contrato)?,
        metadados: externo.metadata,
    })
}

/// Aceita `erc7730-v2` e `erc7730-v2.N.N`; rascunho (`-next`) e candidata (`-rc.N`) mudam sem aviso.
/// Campo que só exista numa versão menor mais nova é recusado pelo nome, nunca ignorado.
fn versao_suportada(schema: &str) -> bool {
    let arquivo = schema.rsplit('/').next().unwrap_or(schema);
    let versao = arquivo
        .strip_prefix("erc7730-v")
        .and_then(|resto| resto.strip_suffix(".schema.json"));
    versao.is_some_and(|versao| {
        let numero = |parte: &str| !parte.is_empty() && parte.bytes().all(|b| b.is_ascii_digit());
        let partes: Vec<&str> = versao.split('.').collect();
        matches!(partes.as_slice(), ["2"] | ["2", _, _]) && partes.into_iter().all(numero)
    }) && !schema.contains(['?', '#'])
}

/// Recusa o que o serde aceitaria mudando o sentido: `null` como ausente, número arredondado e
/// lista no lugar de objeto. O caminho só é montado quando há erro.
fn conferir_valores(valor: &Value, cabe_lista: bool) -> Result<(), (String, &'static str)> {
    let recusar = |motivo| Err((String::new(), motivo));
    match valor {
        Value::Null => recusar("`null` não é aceito"),
        Value::Number(numero) if numero.is_f64() => recusar("número fracionário ou grande demais"),
        Value::Array(_) if !cabe_lista => recusar("lista fora do lugar"),
        Value::Array(lista) => lista.iter().enumerate().try_for_each(|(i, item)| {
            conferir_valores(item, false)
                .map_err(|(resto, motivo)| (format!("[{i}]{resto}"), motivo))
        }),
        Value::Object(campos) => campos.iter().try_for_each(|(nome, campo)| {
            conferir_valores(campo, usa_lista(nome))
                .map_err(|(resto, motivo)| (format!(".{nome}{resto}"), motivo))
        }),
        _ => Ok(()),
    }
}

/// Chaves em que o padrão usa lista.
/// simplificação: olha só o nome, então um mapa chamado `fields` aceita lista com o mesmo sentido;
/// trocar se um tipo novo puder ser lido errado assim.
fn usa_lista(chave: &str) -> bool {
    let de_parametro = ["types", "sources", "senderAddress", "nativeCurrencyAddress"];
    let de_campo = ["deployments", "fields", "ifNotIn", "mustMatch"];
    de_parametro.contains(&chave) || de_campo.contains(&chave)
}

/// Aponta o campo pelo caminho e, quando a chave falta ou sobra, pelo nome dela.
pub(crate) fn ler<T: DeserializeOwned>(valor: Value, onde: &str) -> Result<T, Erro> {
    serde_path_to_error::deserialize(valor).map_err(|erro| {
        let caminho = erro.path().to_string();
        let caminho = match caminho.as_str() {
            "." => onde.into(),
            campo => format!("{onde}.{campo}"),
        };
        let mensagem = erro.inner().to_string();
        let ausente = mensagem
            .strip_prefix("missing field `")
            .and_then(|resto| resto.split('`').next());
        match ausente {
            Some(nome) => recusa(&format!("{caminho}.{nome}"), "campo ausente"),
            None if mensagem.starts_with("unknown field") => recusa(&caminho, "campo desconhecido"),
            None => recusa(&caminho, "valor fora do formato"),
        }
    })
}

fn endereco<'de, D: Deserializer<'de>>(leitor: D) -> Result<Address, D::Error> {
    let texto = String::deserialize(leitor)?;
    ler_endereco(&texto).ok_or_else(|| D::Error::custom("endereço"))
}

fn talvez_endereco<'de, D: Deserializer<'de>>(leitor: D) -> Result<Option<Address>, D::Error> {
    endereco(leitor).map(Some)
}

/// `caminho` começa com um ponto; na raiz não há nome de campo.
pub(crate) fn recusa(caminho: &str, motivo: &'static str) -> Erro {
    let campo = caminho.strip_prefix('.').unwrap_or(caminho);
    match Texto::novo(campo).or_else(|_| Texto::novo("descritor")) {
        Ok(campo) => Erro::DescritorInvalido { campo, motivo },
        Err(erro) => erro,
    }
}
