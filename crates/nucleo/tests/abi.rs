use alloy_dyn_abi::DynSolValue;
use alloy_primitives::{Bytes, U256, hex, keccak256};
use nucleo::{Confianca, Dados, Erro, decodificar};
use serde::Deserialize;
use serde_json::Value;
use std::{fs, path::Path};

const TRANSFERENCIA: &str = include_str!("../../../fixtures/chamadas/erc20-transferencia.json");
const ABI: Confianca = Confianca::AbiConhecida;

#[derive(Deserialize)]
struct Caso {
    calldata: String,
    leitura: Leitura,
}

#[derive(Deserialize)]
struct Leitura {
    funcao: String,
    argumentos: Vec<Value>,
}

fn para_json(v: &DynSolValue) -> Result<Value, String> {
    match v {
        DynSolValue::Address(e) => Ok(Value::String(e.to_checksum(None))),
        DynSolValue::Uint(n, _) => Ok(Value::String(n.to_string())),
        DynSolValue::Int(n, _) => Ok(Value::String(n.to_string())),
        DynSolValue::Bytes(b) => Ok(Value::String(format!("0x{}", hex::encode(b)))),
        DynSolValue::FixedBytes(b, n) => Ok(Value::String(format!("0x{}", hex::encode(&b[..*n])))),
        DynSolValue::String(s) => Ok(Value::String(s.clone())),
        DynSolValue::Bool(f) => Ok(Value::Bool(*f)),
        DynSolValue::Array(v) | DynSolValue::FixedArray(v) | DynSolValue::Tuple(v) => v
            .iter()
            .map(para_json)
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        outro => Err(format!("tipo não previsto: {outro:?}")),
    }
}

fn palavras(sig: &str, itens: &[u64]) -> Result<Dados, String> {
    let mut b = Vec::with_capacity(4 + itens.len() * 32);
    b.extend_from_slice(&keccak256(sig.as_bytes())[..4]);
    for n in itens {
        b.extend_from_slice(&U256::from(*n).to_be_bytes::<32>());
    }
    Dados::try_from(Bytes::from(b)).map_err(|e| e.to_string())
}

fn ler_acervo() -> Result<usize, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/chamadas");
    let mut total = 0;
    for entrada in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let p = entrada.map_err(|e| e.to_string())?.path();
        let texto = fs::read_to_string(&p).map_err(|e| format!("{p:?}: {e}"))?;
        let caso: Caso = serde_json::from_str(&texto).map_err(|e| format!("{p:?}: {e}"))?;
        let dados = Dados::de_hex(&caso.calldata).map_err(|e| format!("{p:?}: {e}"))?;
        let lida =
            decodificar(&caso.leitura.funcao, ABI, &dados).map_err(|e| format!("{p:?}: {e}"))?;
        let got: Vec<_> = lida
            .argumentos
            .iter()
            .map(para_json)
            .collect::<Result<_, _>>()?;
        if got != caso.leitura.argumentos {
            return Err(format!("{p:?}: obtido {got:?}"));
        }
        total += 1;
    }
    Ok(total)
}

#[test]
fn todo_caso_do_acervo_decodifica_com_valores_iguais() {
    let total = ler_acervo().unwrap();
    assert!(total >= 10, "acervo com menos de 10 casos: {total}");
}

#[test]
fn preserva_nome_dos_parametros_e_confianca_recebida() {
    let caso: Caso = serde_json::from_str(TRANSFERENCIA).unwrap();
    let dados = Dados::de_hex(&caso.calldata).unwrap();
    let sig = "transfer(address to, uint256 value)";
    let lida = decodificar(sig, Confianca::SeletorProvavel, &dados).unwrap();
    let nomes: Vec<_> = lida.funcao.inputs.iter().map(|p| p.name.as_str()).collect();
    let got = lida.argumentos.iter().map(|v| para_json(v).unwrap());
    assert_eq!(nomes, ["to", "value"]);
    assert_eq!(lida.confianca, Confianca::SeletorProvavel);
    assert_eq!(format!("{lida:?}"), "ChamadaLida(transfer, 2 argumentos)");
    assert_eq!(got.collect::<Vec<_>>(), caso.leitura.argumentos);
}

#[test]
fn recusa_seletor_diferente_ausente_e_assinatura_invalida() {
    let caso: Caso = serde_json::from_str(TRANSFERENCIA).unwrap();
    let dados = Dados::de_hex(&caso.calldata).unwrap();
    assert_eq!(
        decodificar("approve(address,uint256)", Confianca::Desconhecida, &dados),
        Err(Erro::SeletorDiferente)
    );
    for hex in ["0x", "0xa9059c"] {
        let curto = Dados::de_hex(hex).unwrap();
        assert_eq!(decodificar("deposit()", ABI, &curto), Err(Erro::SemSeletor));
    }
    let arg = palavras("f(uint256)", &[0]).unwrap();
    let base = "f(uint256 ";
    let limite = format!("{base}{})", "a".repeat(2048 - base.len() - 1));
    let longa = format!("{base}{})", "a".repeat(2049 - base.len() - 1));
    assert!(decodificar(&limite, ABI, &arg).is_ok());
    for sig in ["", "transfer", &longa, "f(A.B)", "f(uint08)"] {
        assert_eq!(decodificar(sig, ABI, &arg), Err(Erro::AssinaturaInvalida));
    }
}

#[test]
fn recusa_dados_truncados_e_sobra_no_fim() {
    let caso: Caso = serde_json::from_str(TRANSFERENCIA).unwrap();
    let b = Dados::de_hex(&caso.calldata).unwrap().bytes().clone();
    let trunc = Dados::try_from(b.slice(..b.len() - 1)).unwrap();
    let mut extra = b.to_vec();
    extra.push(0);
    let sobra = Dados::try_from(Bytes::from(extra)).unwrap();
    let f = caso.leitura.funcao.as_str();
    assert_eq!(decodificar(f, ABI, &trunc), Err(Erro::DadosTruncados));
    assert_eq!(
        decodificar(f, ABI, &sobra),
        Err(Erro::SobraNoFim { bytes: 1 })
    );
}

#[test]
fn recusa_tipo_invalido_e_codificacao_fora_do_padrao() {
    let b = palavras("f(bool)", &[2]).unwrap();
    assert_eq!(
        decodificar("f(bool)", ABI, &b),
        Err(Erro::ArgumentosInvalidos)
    );
    let sig = "f(uint256[],uint256[])";
    let dup = palavras(sig, &[64, 64, 1, 9]).unwrap();
    assert_eq!(decodificar(sig, ABI, &dup), Err(Erro::NaoCanonico));
}

#[test]
fn respeita_limites_de_profundidade_quantidade_e_memoria() {
    let ok = format!("f({}uint256{}[])", "(".repeat(14), ")".repeat(14));
    let alta = format!("f({}uint256{}[])", "(".repeat(15), ")".repeat(15));
    assert!(decodificar(&ok, ABI, &palavras(&ok, &[32, 1, 7]).unwrap()).is_ok());
    let res = decodificar(&alta, ABI, &palavras(&alta, &[32, 1, 7]).unwrap());
    assert_eq!(res, Err(Erro::ArgumentosDemais));
    let mut itens = vec![32, 2047];
    itens.resize(2049, 1);
    let d_ok = palavras("f((uint8)[])", &itens).unwrap();
    assert!(decodificar("f((uint8)[])", ABI, &d_ok).is_ok());
    itens[1] = 2048;
    itens.push(1);
    let d_alta = palavras("f((uint8)[])", &itens).unwrap();
    assert_eq!(
        decodificar("f((uint8)[])", ABI, &d_alta),
        Err(Erro::ArgumentosDemais)
    );
    let mut bomba = vec![32, 1000];
    bomba.resize(1002, 32_000);
    bomba.push(65_536);
    bomba.resize(3051, 0);
    let d_bomba = palavras("f(bytes[])", &bomba).unwrap();
    assert_eq!(
        decodificar("f(bytes[])", ABI, &d_bomba),
        Err(Erro::ArgumentosDemais)
    );
}
