//! Parte `display` do descritor: quais funções e mensagens ele explica e quais campos mostra.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};

use alloy_dyn_abi::{
    Specifier,
    eip712::parser::{EncodeType, PropDef},
};
use alloy_json_abi::{Function, Param};
use serde::{Deserialize, Deserializer, de::Error as _};
use serde_json::{Map, Value};

use crate::{
    Erro, Texto, Valor,
    descritor::{LIMITE_DESCRITOR, ler, recusa},
    mensagem::tipo_canonico,
};

/// A chave se repete no caminho de cada campo, então precisa de teto. A maior do registro oficial
/// tem 1,3 KB.
const LIMITE_CHAVE: usize = 8 * 1024;

/// Como explicar uma função ou mensagem, com as referências a `display.definitions` já resolvidas.
#[derive(Debug, Clone, PartialEq)]
pub struct Formato {
    pub proposito: Proposito,
    /// Frase com caminhos entre chaves, ainda sem os valores.
    pub frase: Option<Texto>,
    pub itens: Vec<Item>,
}

/// O que a função ou mensagem faz, nas palavras de quem escreveu o descritor.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Proposito {
    Frase(Texto),
    Lista(BTreeMap<Texto, Texto>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Campo(CampoDescrito),
    Grupo {
        /// Os caminhos relativos dos itens partem deste.
        caminho: Option<String>,
        rotulo: Option<Texto>,
        iteracao: Option<Iteracao>,
        itens: Vec<Item>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct CampoDescrito {
    pub origem: Origem,
    pub rotulo: Option<Texto>,
    /// Nome do formato e parâmetros do descritor, já juntos com os da definição e sem conferir.
    pub formato: Option<String>,
    pub parametros: Map<String, Value>,
    pub visibilidade: Visibilidade,
    /// Texto mostrado antes de cada item de uma lista.
    pub separador: Option<Texto>,
    pub cifra: Option<Cifra>,
}

/// De onde vem o valor do campo.
#[derive(Debug, Clone, PartialEq)]
pub enum Origem {
    Caminho(String),
    /// Texto sem escapar: passe por [`Texto`] antes de mostrar.
    Fixo(Valor),
}

/// Ordem das listas de um grupo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Iteracao {
    #[serde(rename = "sequential")]
    UmaPorVez,
    #[serde(rename = "bundled")]
    Intercalada,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Visibilidade {
    #[serde(rename = "always")]
    Sempre,
    #[serde(rename = "optional")]
    Opcional,
    #[serde(rename = "never")]
    Nunca,
    /// Aparece quando o valor não é nenhum destes.
    #[serde(rename = "ifNotIn", deserialize_with = "nao_vazia")]
    SeForaDe(Vec<Valor>),
    /// Fica oculto, e outro valor é erro.
    #[serde(rename = "mustMatch", deserialize_with = "nao_vazia")]
    ExigirUmDe(Vec<Valor>),
}

/// Valor cifrado na rede.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cifra {
    #[serde(rename = "scheme")]
    pub esquema: String,
    #[serde(rename = "plaintextType")]
    pub tipo: Option<String>,
    #[serde(rename = "fallbackLabel")]
    pub rotulo: Option<Texto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExibicaoExterna {
    #[serde(default)]
    definitions: BTreeMap<String, Value>,
    formats: BTreeMap<String, FormatoExterno>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FormatoExterno {
    #[serde(rename = "$id")]
    _id: Option<String>,
    intent: Proposito,
    #[serde(rename = "interpolatedIntent")]
    frase: Option<Texto>,
    #[serde(default)]
    fields: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GrupoExterno {
    #[serde(rename = "$id")]
    _id: Option<String>,
    path: Option<String>,
    label: Option<Texto>,
    iteration: Option<Iteracao>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CampoExterno {
    #[serde(rename = "$id")]
    id: Option<String>,
    #[serde(rename = "$ref")]
    referencia: Option<String>,
    path: Option<String>,
    value: Option<Valor>,
    label: Option<Texto>,
    format: Option<String>,
    #[serde(default)]
    params: Map<String, Value>,
    visible: Option<Visibilidade>,
    separator: Option<Texto>,
    encryption: Option<Cifra>,
}

/// Definições com o tamanho de cada uma. Cada referência copia a sua, e o total copiado tem teto:
/// sem ele, um descritor de 1 MiB viraria gigabytes.
struct Definicoes {
    lidas: BTreeMap<String, (CampoExterno, usize)>,
    copiado: usize,
}

pub(crate) fn ler_formatos(
    exibicao: ExibicaoExterna,
    de_contrato: bool,
) -> Result<BTreeMap<String, Formato>, Erro> {
    let mut lidas = BTreeMap::new();
    for (nome, valor) in exibicao.definitions {
        let onde = format!(".display.definitions.{nome}");
        let tamanho = valor.to_string().len();
        let campo: CampoExterno = ler(valor, &onde)?;
        if campo.referencia.is_some() || campo.path.is_some() || campo.value.is_some() {
            return Err(recusa(
                &onde,
                "definição não aceita `$ref`, `path` nem `value`",
            ));
        }
        conferir_params(&campo, &onde)?;
        lidas.insert(nome, (campo, tamanho));
    }
    let mut definicoes = Definicoes { lidas, copiado: 0 };
    let mut seletores = BTreeSet::new();
    let mut formatos = BTreeMap::new();
    for (chave, formato) in exibicao.formats {
        let onde = format!(".display.formats.{chave}");
        if !chave_valida(&chave) {
            return Err(recusa(
                &onde,
                "não é função nem tipo de mensagem de até 8 KiB",
            ));
        }
        if de_contrato {
            let funcao = Function::parse(&chave).ok();
            let funcao = funcao.filter(|f| f.inputs.iter().all(|tipo| tipo.resolve().is_ok()));
            let funcao = funcao.ok_or_else(|| recusa(&onde, "função inválida"))?;
            if !parametros_unicos(&funcao.inputs) {
                return Err(recusa(&onde, "dois parâmetros com o mesmo nome"));
            }
            if !seletores.insert(funcao.selector()) {
                return Err(recusa(&onde, "mesmo seletor de outra função descrita"));
            }
        } else if !mensagem_valida(&chave) {
            return Err(recusa(&onde, "não é um `encodeType` da EIP-712"));
        }
        if matches!(&formato.intent, Proposito::Lista(lista) if lista.is_empty()) {
            return Err(recusa(&format!("{onde}.intent"), "lista vazia"));
        }
        let formato = Formato {
            proposito: formato.intent,
            frase: formato.frase,
            itens: definicoes.ler_itens(formato.fields, &onde)?,
        };
        formatos.insert(chave, formato);
    }
    Ok(formatos)
}

impl Definicoes {
    fn ler_itens(&mut self, itens: Vec<Value>, onde: &str) -> Result<Vec<Item>, Erro> {
        let numerados = itens.into_iter().enumerate();
        numerados
            .map(|(i, item)| self.ler_item(item, &format!("{onde}.fields[{i}]")))
            .collect()
    }

    fn ler_item(&mut self, mut item: Value, onde: &str) -> Result<Item, Erro> {
        // Tirar os itens antes evita reler o grupo inteiro a cada nível.
        let itens = item.as_object_mut().and_then(|item| item.remove("fields"));
        if let Some(itens) = itens {
            let Value::Array(itens) = itens else {
                return Err(recusa(&format!("{onde}.fields"), "valor fora do formato"));
            };
            let grupo: GrupoExterno = ler(item, onde)?;
            return Ok(Item::Grupo {
                caminho: grupo.path,
                rotulo: grupo.label,
                iteracao: grupo.iteration,
                itens: self.ler_itens(itens, onde)?,
            });
        }
        let mut campo: CampoExterno = ler(item, onde)?;
        if let Some(referencia) = &campo.referencia {
            self.completar(&referencia.clone(), &mut campo, onde)?;
        }
        conferir_params(&campo, onde)?;
        let origem = match (campo.path, campo.value) {
            (Some(caminho), None) => Origem::Caminho(caminho),
            (None, Some(valor)) => Origem::Fixo(valor),
            _ => return Err(recusa(onde, "aceita só um: `path` ou `value`")),
        };
        Ok(Item::Campo(CampoDescrito {
            origem,
            rotulo: campo.label,
            formato: campo.format,
            parametros: campo.params,
            visibilidade: campo.visible.unwrap_or(Visibilidade::Sempre),
            separador: campo.separator,
            cifra: campo.encryption,
        }))
    }

    /// Traz da definição o que o campo não diz. Nos parâmetros, os do campo vencem.
    fn completar(&mut self, nome: &str, campo: &mut CampoExterno, onde: &str) -> Result<(), Erro> {
        if campo.id.is_some() || campo.format.is_some() {
            return Err(recusa(onde, "referência não aceita `$id` nem `format`"));
        }
        if let Some((nome, _)) = campo.params.iter().find(|(_, valor)| !valor.is_string()) {
            let onde = format!("{onde}.params.{nome}");
            return Err(recusa(&onde, "numa referência, só aceita texto"));
        }
        let nome = nome.strip_prefix("$.display.definitions.");
        let Some((modelo, tamanho)) = nome.and_then(|nome| self.lidas.get(nome)) else {
            return Err(recusa(&format!("{onde}.$ref"), "definição inexistente"));
        };
        self.copiado += tamanho;
        if self.copiado > LIMITE_DESCRITOR {
            return Err(recusa(&format!("{onde}.$ref"), "referências demais"));
        }
        let mut params = modelo.params.clone();
        params.append(&mut campo.params);
        campo.params = params;
        campo.format = modelo.format.clone();
        campo.label = campo.label.take().or_else(|| modelo.label.clone());
        campo.visible = campo.visible.take().or_else(|| modelo.visible.clone());
        campo.separator = campo.separator.take().or_else(|| modelo.separator.clone());
        campo.encryption = campo
            .encryption
            .take()
            .or_else(|| modelo.encryption.clone());
        Ok(())
    }
}

fn conferir_params(campo: &CampoExterno, onde: &str) -> Result<(), Erro> {
    if campo.format.is_none() && !campo.params.is_empty() {
        return Err(recusa(
            &format!("{onde}.format"),
            "falta para usar `params`",
        ));
    }
    Ok(())
}

/// Nome colado nos parênteses e sem espaço antes: mais estrito que o schema.
fn chave_valida(chave: &str) -> bool {
    let nome = chave.split('(').next().unwrap_or(chave);
    let permitido = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b':';
    chave.len() <= LIMITE_CHAVE
        && nome.len() < chave.len()
        && chave.ends_with(')')
        && !chave.contains(char::is_control)
        && nome.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && nome.bytes().all(permitido)
}

/// Os campos apontam para o parâmetro pelo nome; sem nome, ele só não pode ser apontado.
fn nomes_unicos<'a>(mut nomes: impl Iterator<Item = &'a str>) -> bool {
    let mut vistos = BTreeSet::new();
    nomes.all(|nome| nome.is_empty() || vistos.insert(nome))
}

fn parametros_unicos(parametros: &[Param]) -> bool {
    nomes_unicos(parametros.iter().map(|p| p.name.as_str()))
        && parametros.iter().all(|p| parametros_unicos(&p.components))
}

/// Só aceita a forma canônica: assim cada mensagem tem uma única chave.
fn mensagem_valida(chave: &str) -> bool {
    EncodeType::parse(chave).is_ok_and(|lida| {
        let declarado = |nome: &str| lida.types.iter().any(|tipo| tipo.type_name == nome);
        lida.types.iter().all(|tipo| {
            let canonico = |p: &PropDef<'_>| tipo_canonico(p.ty.span(), declarado);
            nomes_unicos(tipo.props.iter().map(|p| p.name)) && tipo.props.iter().all(canonico)
        }) && lida.canonicalize().is_ok_and(|canonica| canonica == chave)
    })
}

fn nao_vazia<'de, D: Deserializer<'de>>(leitor: D) -> Result<Vec<Valor>, D::Error> {
    let valores = Vec::deserialize(leitor)?;
    if valores.is_empty() {
        return Err(D::Error::custom("lista vazia"));
    }
    Ok(valores)
}
