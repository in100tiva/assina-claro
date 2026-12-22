use alloc::{format, string::String, vec::Vec};
use core::fmt;

use alloy_dyn_abi::{
    DynSolType, DynSolValue,
    eip712::{Eip712Types, Resolver},
};
use alloy_primitives::{Address, B256, keccak256};
use serde_json::{Map, Value};

use crate::{Entrada, Erro, Texto, entrada::conferir_tamanho};

const DOMINIO: &str = "EIP712Domain";
const CAMPOS_DO_DOMINIO: [(&str, &str); 5] = [
    ("name", "string"),
    ("version", "string"),
    ("chainId", "uint256"),
    ("verifyingContract", "address"),
    ("salt", "bytes32"),
];

/// Mensagem EIP-712 lida por inteiro: tudo o que está aqui entra no hash assinado.
#[derive(Clone, PartialEq)]
pub struct MensagemLida {
    /// Rede, contrato verificador e hash que a carteira assina.
    pub entrada: Entrada,
    pub dominio: DynSolValue,
    pub conteudo: DynSolValue,
    pub alertas: Vec<Alerta>,
}

/// Sem os valores: a mensagem pode trazer dado pessoal e não deve parar em log.
impl fmt::Debug for MensagemLida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MensagemLida({:?}, {:?})", self.entrada, self.alertas)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Alerta {
    #[error("a mensagem não diz a rede: a assinatura pode valer em qualquer uma")]
    SemRede,
    #[error("a mensagem não diz o contrato que vai conferir a assinatura")]
    SemContrato,
}

/// Lê o JSON que a carteira recebe em `eth_signTypedData_v4`.
///
/// Recusa o que não entra no hash e o que cada carteira interpreta de um jeito.
pub fn ler_mensagem(json: &str) -> Result<MensagemLida, Erro> {
    conferir_tamanho(json.len())?;
    let raiz: Value = serde_json::from_str(json).map_err(|erro| Erro::JsonInvalido {
        linha: erro.line(),
        coluna: erro.column(),
    })?;
    if tem_chave_repetida(json, &raiz) {
        return Err(recusa("mensagem", "chave repetida"));
    }
    let raiz = objeto(&raiz, "mensagem")?;
    so_chaves(
        raiz,
        &["types", "primaryType", "domain", "message"],
        "mensagem",
    )?;

    let tipos = valor(raiz, "types", "mensagem")?;
    conferir_tipos(objeto(tipos, "types")?)?;
    let primario = texto(raiz, "primaryType", "mensagem")?;
    // O Alloy resolveria `uint256` ou `Mail[]`, e ignoraria `message` com o próprio domínio.
    if primario == DOMINIO || tipos.get(primario).is_none() {
        return Err(recusa("primaryType", "não é um dos tipos declarados"));
    }

    let resolvedor: Resolver = serde_json::from_value::<Eip712Types>(tipos.clone())
        .map_err(|_| recusa("types", "tipo malformado"))?
        .into();
    let ler = |tipo: &str, campo: &str| -> Result<(DynSolValue, B256), Erro> {
        let resolvido = resolvedor
            .resolve(tipo)
            .map_err(|_| recusa(campo, "tipo circular, inexistente ou aninhado demais"))?;
        let lido = ler_valor(&resolvido, valor(raiz, campo, "mensagem")?, campo)?;
        let hash = resolvedor
            .eip712_data_word(&lido)
            .map_err(|_| recusa(campo, "não foi possível calcular o hash"))?;
        Ok((lido, hash))
    };
    // O domínio passa pelo tipo declarado: o do Alloy contaria campo que não entra no hash.
    let (dominio, hash_do_dominio) = ler(DOMINIO, "domain")?;
    let (conteudo, hash_do_conteudo) = ler(primario, "message")?;

    let rede = campo_do_dominio(&dominio, "chainId")
        .and_then(DynSolValue::as_uint)
        .map(|(rede, _)| rede);
    let contrato =
        campo_do_dominio(&dominio, "verifyingContract").and_then(DynSolValue::as_address);
    let mut alertas = Vec::new();
    if rede.is_none_or(|rede| rede.is_zero()) {
        alertas.push(Alerta::SemRede);
    }
    if contrato.is_none_or(|contrato| contrato.is_zero()) {
        alertas.push(Alerta::SemContrato);
    }
    let hash = keccak256([&[0x19, 0x01], &hash_do_dominio[..], &hash_do_conteudo[..]].concat());
    Ok(MensagemLida {
        entrada: Entrada::Mensagem {
            rede,
            contrato,
            hash,
        },
        dominio,
        conteudo,
        alertas,
    })
}

fn conferir_tipos(tipos: &Map<String, Value>) -> Result<(), Erro> {
    if !tipos.contains_key(DOMINIO) {
        return Err(recusa("types", "falta declarar EIP712Domain"));
    }
    for (nome, membros) in tipos {
        let onde = format!("types.{nome}");
        let ambiguo = corte(nome).is_some_and(|inicio| tipos.contains_key(inicio));
        if !nome_valido(nome) || ambiguo || DynSolType::parse(nome).is_ok() {
            return Err(recusa(&onde, "nome de tipo inválido"));
        }
        let membros = membros
            .as_array()
            .ok_or_else(|| recusa(&onde, "deveria ser uma lista"))?;
        let mut vistos = Vec::with_capacity(membros.len());
        for membro in membros {
            let membro = objeto(membro, &onde)?;
            so_chaves(membro, &["name", "type"], &onde)?;
            let campo = texto(membro, "name", &onde)?;
            let tipo = texto(membro, "type", &onde)?;
            if !nome_valido(campo) || vistos.contains(&campo) {
                return Err(recusa(&onde, "nome de campo inválido ou repetido"));
            }
            vistos.push(campo);
            let caminho = format!("{onde}.{campo}");
            if !tipo_canonico(tipo, |base| tipos.contains_key(base)) {
                return Err(recusa(&caminho, "tipo fora do EIP-712"));
            }
            // A MetaMask corta o nome no `:` e no `$` ao juntar os tipos, e chega a outro hash.
            let base = tipo.split('[').next().unwrap_or(tipo);
            if tipos.contains_key(base) && (corte(nome).is_some() || corte(base).is_some()) {
                return Err(recusa(&caminho, "`:` ou `$` em tipo composto"));
            }
            if nome == DOMINIO && !CAMPOS_DO_DOMINIO.contains(&(campo, tipo)) {
                return Err(recusa(&caminho, "campo de domínio desconhecido"));
            }
        }
    }
    Ok(())
}

/// `:` não é do EIP-712, mas aparece em mensagens reais, como `Exchange:Withdraw`.
/// O teto existe porque o nome é copiado em cada item de uma lista.
fn nome_valido(nome: &str) -> bool {
    let permitido = |b: u8| b.is_ascii_alphanumeric() || b"_$:".contains(&b);
    (1..=128).contains(&nome.len()) && nome.bytes().all(permitido)
}

/// Começo do nome até o primeiro `:` ou `$`, se houver.
fn corte(nome: &str) -> Option<&str> {
    nome.find([':', '$']).map(|fim| &nome[..fim])
}

/// Fora daqui ficam `uint`, `uint08`, `function` e tuplas, que o Alloy aceitaria.
pub(crate) fn tipo_canonico(tipo: &str, declarado: impl Fn(&str) -> bool) -> bool {
    let (base, lista) = tipo.split_at(tipo.find('[').unwrap_or(tipo.len()));
    let basico = || {
        DynSolType::parse(base).is_ok_and(|lido| {
            !matches!(lido, DynSolType::Function | DynSolType::Tuple(_))
                && lido.sol_type_name() == base
        })
    };
    !lista.contains("[0") && (declarado(base) || basico())
}

/// Lê o valor pelo tipo. O erro traz o caminho do campo, nunca o valor.
fn ler_valor(tipo: &DynSolType, valor: &Value, campo: &str) -> Result<DynSolValue, Erro> {
    match tipo {
        DynSolType::CustomStruct {
            name,
            prop_names,
            tuple,
        } => {
            let membros = objeto(valor, campo)?;
            let nomes: Vec<&str> = prop_names.iter().map(String::as_str).collect();
            so_chaves(membros, &nomes, campo)?;
            let lidos = prop_names.iter().zip(tuple).map(|(nome, tipo)| {
                let membro = self::valor(membros, nome, campo)?;
                ler_valor(tipo, membro, &format!("{campo}.{nome}"))
            });
            Ok(DynSolValue::CustomStruct {
                name: name.clone(),
                prop_names: prop_names.clone(),
                tuple: lidos.collect::<Result<_, _>>()?,
            })
        }
        DynSolType::Array(tipo) => Ok(DynSolValue::Array(ler_itens(tipo, valor, campo)?)),
        DynSolType::FixedArray(tipo, tamanho) => {
            let itens = ler_itens(tipo, valor, campo)?;
            if itens.len() != *tamanho {
                return Err(recusa(campo, "quantidade de itens diferente do tipo"));
            }
            Ok(DynSolValue::FixedArray(itens))
        }
        _ if forma_unica(tipo, valor) => tipo
            .coerce_json(valor)
            .map_err(|_| recusa(campo, "valor não cabe no tipo")),
        _ => Err(recusa(campo, "valor fora da forma aceita para o tipo")),
    }
}

fn ler_itens(tipo: &DynSolType, valor: &Value, campo: &str) -> Result<Vec<DynSolValue>, Erro> {
    let itens = valor
        .as_array()
        .ok_or_else(|| recusa(campo, "deveria ser uma lista"))?;
    let ler = |(i, item)| ler_valor(tipo, item, &format!("{campo}[{i}]"));
    itens.iter().enumerate().map(ler).collect()
}

/// Só a forma que toda carteira lê do mesmo jeito.
fn forma_unica(tipo: &DynSolType, valor: &Value) -> bool {
    match (tipo, valor) {
        (DynSolType::Bool, Value::Bool(_)) | (DynSolType::String, Value::String(_)) => true,
        // Acima de 2^53 o JavaScript arredonda o número: só vale como texto.
        (DynSolType::Uint(_) | DynSolType::Int(_), Value::Number(numero)) => numero
            .as_i64()
            .is_some_and(|numero| numero.unsigned_abs() < 1 << 53),
        (DynSolType::Uint(_), Value::String(texto)) => match texto.strip_prefix("0x") {
            Some(digitos) => so_digitos(digitos, 16),
            None => so_digitos(texto, 10),
        },
        (DynSolType::Int(_), Value::String(texto)) => {
            so_digitos(texto.strip_prefix('-').unwrap_or(texto), 10)
        }
        (DynSolType::Bytes | DynSolType::FixedBytes(_), Value::String(texto)) => {
            texto.starts_with("0x")
        }
        (DynSolType::Address, Value::String(texto)) => ler_endereco(texto).is_some(),
        _ => false,
    }
}

/// Com maiúsculas e minúsculas misturadas, o checksum EIP-55 tem de bater.
pub(crate) fn ler_endereco(texto: &str) -> Option<Address> {
    let digitos = texto.strip_prefix("0x")?;
    let minusculo = !digitos.bytes().any(|b| b.is_ascii_uppercase());
    let maiusculo = !digitos.bytes().any(|b| b.is_ascii_lowercase());
    if minusculo || maiusculo {
        return texto.parse().ok();
    }
    Address::parse_checksummed(texto, None).ok()
}

pub(crate) fn so_digitos(texto: &str, base: u32) -> bool {
    !texto.is_empty() && texto.chars().all(|c| c.is_digit(base))
}

fn campo_do_dominio<'a>(dominio: &'a DynSolValue, nome: &str) -> Option<&'a DynSolValue> {
    let (_, nomes, valores) = dominio.as_custom_struct()?;
    valores.get(nomes.iter().position(|campo| campo == nome)?)
}

fn objeto<'a>(valor: &'a Value, campo: &str) -> Result<&'a Map<String, Value>, Erro> {
    valor
        .as_object()
        .ok_or_else(|| recusa(campo, "deveria ser um objeto"))
}

fn valor<'a>(objeto: &'a Map<String, Value>, nome: &str, campo: &str) -> Result<&'a Value, Erro> {
    objeto
        .get(nome)
        .ok_or_else(|| recusa(&format!("{campo}.{nome}"), "campo ausente"))
}

fn texto<'a>(objeto: &'a Map<String, Value>, nome: &str, campo: &str) -> Result<&'a str, Erro> {
    valor(objeto, nome, campo)?
        .as_str()
        .ok_or_else(|| recusa(&format!("{campo}.{nome}"), "deveria ser um texto"))
}

fn so_chaves(objeto: &Map<String, Value>, aceitas: &[&str], campo: &str) -> Result<(), Erro> {
    match objeto
        .keys()
        .find(|chave| !aceitas.contains(&chave.as_str()))
    {
        Some(chave) => Err(recusa(
            &format!("{campo}.{chave}"),
            "campo que não entra no hash assinado",
        )),
        None => Ok(()),
    }
}

fn recusa(campo: &str, motivo: &'static str) -> Erro {
    match Texto::novo(campo) {
        Ok(campo) => Erro::MensagemInvalida { campo, motivo },
        Err(erro) => erro,
    }
}

/// Em JSON válido há um `:` fora de texto por chave: se sobra algum, uma chave repetida sumiu
/// na leitura, e a carteira poderia usar justamente o valor que sumiu.
pub(crate) fn tem_chave_repetida(json: &str, lido: &Value) -> bool {
    let (mut dentro_de_texto, mut escapado, mut chaves) = (false, false, 0);
    for byte in json.bytes() {
        match byte {
            _ if escapado => escapado = false,
            b'\\' => escapado = true,
            b'"' => dentro_de_texto = !dentro_de_texto,
            b':' if !dentro_de_texto => chaves += 1,
            _ => {}
        }
    }
    chaves != contar_chaves(lido)
}

fn contar_chaves(valor: &Value) -> usize {
    match valor {
        Value::Object(campos) => campos.len() + campos.values().map(contar_chaves).sum::<usize>(),
        Value::Array(itens) => itens.iter().map(contar_chaves).sum(),
        _ => 0,
    }
}
