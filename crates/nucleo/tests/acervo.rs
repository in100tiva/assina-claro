// Confere o formato dos casos em fixtures/ (regras em fixtures/README.md).

use alloy_primitives::{Address, B256, U256, hex, keccak256};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

type Validador = fn(&str) -> Result<(), String>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Origem {
    url: String,
    nota: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LeituraChamada {
    funcao: String,
    #[serde(rename = "argumentos")]
    _argumentos: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Chamada {
    descricao: String,
    origem: Origem,
    rede: u64,
    destino: String,
    valor: String,
    calldata: String,
    leitura: LeituraChamada,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MensagemTipada {
    types: BTreeMap<String, Value>,
    #[serde(rename = "primaryType")]
    primary_type: String,
    #[serde(rename = "domain")]
    _domain: Value,
    #[serde(rename = "message")]
    _message: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LeituraMensagem {
    tipo_primario: String,
    hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mensagem {
    descricao: String,
    origem: Origem,
    mensagem: MensagemTipada,
    leitura: LeituraMensagem,
}

fn exigir(ok: bool, msg: &str) -> Result<(), String> {
    ok.then_some(()).ok_or_else(|| msg.into())
}

fn validar_cabecalho(descricao: &str, origem: &Origem) -> Result<(), String> {
    exigir(!descricao.trim().is_empty(), "descricao vazia")?;
    exigir(!origem.nota.trim().is_empty(), "origem.nota vazia")?;
    exigir(
        origem.url.starts_with("https://"),
        "origem.url sem https://",
    )
}

fn hex_minusculo(texto: &str, campo: &str) -> Result<Vec<u8>, String> {
    let r = texto
        .strip_prefix("0x")
        .ok_or_else(|| format!("{campo} sem 0x"))?;
    let ok = r
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase());
    exigir(ok, &format!("{campo} não é hex minúsculo"))?;
    hex::decode(r).map_err(|e| format!("{campo} inválido: {e}"))
}

fn validar_chamada(texto: &str) -> Result<(), String> {
    let c: Chamada = serde_json::from_str(texto).map_err(|e| format!("JSON inválido: {e}"))?;
    validar_cabecalho(&c.descricao, &c.origem)?;
    exigir(c.rede > 0, "rede deve ser maior que zero")?;
    Address::parse_checksummed(&c.destino, None).map_err(|e| format!("destino checksum: {e}"))?;
    let dec = !c.valor.is_empty() && c.valor.bytes().all(|b| b.is_ascii_digit());
    exigir(dec, "valor deve ser decimal não vazio")?;
    U256::from_str_radix(&c.valor, 10).map_err(|e| format!("valor fora de 256 bits: {e}"))?;
    let b = hex_minusculo(&c.calldata, "calldata")?;
    exigir(b.len() >= 4, "calldata menor que 4 bytes")?;
    let sel = keccak256(c.leitura.funcao.as_bytes());
    exigir(b[..4] == sel[..4], "seletor divergente")?;
    exigir((b.len() - 4).is_multiple_of(32), "calldata múltiplo de 32")
}

fn validar_mensagem(texto: &str) -> Result<(), String> {
    let m: Mensagem = serde_json::from_str(texto).map_err(|e| format!("JSON inválido: {e}"))?;
    validar_cabecalho(&m.descricao, &m.origem)?;
    let tp = &m.leitura.tipo_primario;
    exigir(&m.mensagem.primary_type == tp, "primaryType divergente")?;
    exigir(m.mensagem.types.contains_key(tp), "tipo não declarado")?;
    let bytes = hex_minusculo(&m.leitura.hash, "hash")?;
    B256::try_from(bytes.as_slice()).map_err(|_| "hash deve ter 32 bytes".to_string())?;
    Ok(())
}

fn conferir_pasta(sub: &str, validar: Validador, erros: &mut Vec<String>) -> usize {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(sub);
    let Ok(entradas) = fs::read_dir(&dir) else {
        erros.push(format!("{}: falha ao ler pasta", dir.display()));
        return 0;
    };
    let mut total = 0;
    for entrada in entradas {
        let Ok(e) = entrada else {
            erros.push(format!("{}: entrada ilegível", dir.display()));
            continue;
        };
        total += 1;
        let p = e.path();
        let res = fs::read_to_string(&p)
            .map_err(|err| format!("falha ao ler: {err}"))
            .and_then(|s| validar(&s));
        if let Err(motivo) = res {
            erros.push(format!("{}: {motivo}", p.display()));
        }
    }
    total
}

fn trocar(base: &str, v: Validador, casos: &[(&str, &str, &str)]) -> Result<(), String> {
    v(base).map_err(|e| format!("base inválida: {e}"))?;
    for (de, para, esp) in casos {
        let alt = base.replacen(de, para, 1);
        exigir(alt != base, &format!("trecho ausente: {de}"))?;
        let err = v(&alt)
            .err()
            .ok_or_else(|| format!("deveria falhar: {esp}"))?;
        exigir(
            err.contains(esp),
            &format!("esperava '{esp}', veio '{err}'"),
        )?;
    }
    Ok(())
}

#[test]
fn todo_caso_do_acervo_segue_o_formato() {
    let mut erros = Vec::new();
    let total = conferir_pasta("chamadas", validar_chamada, &mut erros)
        + conferir_pasta("mensagens", validar_mensagem, &mut erros);
    assert!(erros.is_empty(), "{}", erros.join("\n"));
    assert!(total >= 10, "acervo com menos de 10 casos: {total}");
}

#[test]
fn chamada_invalida_e_recusada() {
    let base = include_str!("../../../fixtures/chamadas/erc20-transferencia.json");
    let max_mais_1 =
        "\"115792089237316195423570985008687907853269984665640564039457584007913129639936\"";
    let casos = [
        ("0xa9059cbb", "0xdeadbeef", "seletor"),
        ("transfer(", "approve(", "seletor"),
        ("0xa9059cbb", "a9059cbb", "0x"),
        ("017d7840", "017D7840", "minúsculo"),
        ("017d7840\"", "017d\"", "múltiplo de 32"),
        ("\"destino\": \"0xA", "\"destino\": \"0xa", "checksum"),
        ("\"0\"", "\"\"", "decimal"),
        ("\"0\"", "\"1.0\"", "decimal"),
        ("\"0\"", "\"1_0\"", "decimal"),
        ("\"0\"", max_mais_1, "256 bits"),
        ("\"rede\": 1", "\"rede\": 0", "maior que zero"),
        ("https://", "http://", "https://"),
        ("\"rede\": 1,", "\"rede\": 1,\"x\":1,", "unknown field"),
    ];
    assert_eq!(trocar(base, validar_chamada, &casos), Ok(()));
    for chave in ["descricao", "nota", "origem"] {
        let mut j: Value = serde_json::from_str(base).expect("json");
        match chave {
            "nota" => j["origem"]["nota"] = " ".into(),
            "origem" => _ = j.as_object_mut().expect("obj").remove("origem"),
            _ => j[chave] = " ".into(),
        }
        let err = validar_chamada(&j.to_string()).expect_err(chave);
        assert!(err.contains(chave), "{err}");
    }
}

#[test]
fn mensagem_invalida_e_recusada() {
    let base = include_str!("../../../fixtures/mensagens/eip712-mail.json");
    let casos = [
        ("\"Mail\",", "\"Person\",", "primaryType"),
        ("\"Mail\": [", "\"Outra\": [", "não declarado"),
        ("30957bd2", "3095", "32 bytes"),
        ("0xbe609aee", "be609aee", "0x"),
        ("be609aee", "BE609AEE", "minúsculo"),
        ("https://", "http://", "https://"),
        ("\"Mail\",", "\"Mail\",\"x\":1,", "unknown field"),
    ];
    assert_eq!(trocar(base, validar_mensagem, &casos), Ok(()));
}
