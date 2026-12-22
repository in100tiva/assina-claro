use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use alloy_primitives::B256;
use nucleo::{Contexto, Descritor, Erro, Implantacao, LIMITE_DESCRITOR, Valor, ler_descritor};
use serde_json::{Value, json};

const RECUSAS: &str = include_str!("../../../fixtures/recusas/erc7730.json");

/// Descritores oficiais, sem alteração, pelo nome do arquivo.
fn amostra() -> BTreeMap<String, Value> {
    let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/descritores");
    let arquivos = fs::read_dir(pasta).into_iter().flatten().flatten();
    let ler = |arquivo: fs::DirEntry| {
        let texto = fs::read_to_string(arquivo.path()).unwrap_or_default();
        let nome = arquivo.file_name().to_string_lossy().into_owned();
        (nome, serde_json::from_str(&texto).unwrap_or_default())
    };
    arquivos.map(ler).collect()
}

fn ler(json: &Value) -> Result<Descritor, Erro> {
    ler_descritor(&json.to_string())
}

#[test]
fn toda_a_amostra_oficial_e_lida() {
    let amostra = amostra();
    assert!(amostra.len() >= 20);
    for (nome, json) in amostra {
        let lido = ler(&json).unwrap_or_else(|erro| unreachable!("{nome}: {erro}"));
        let (tipo, implantacoes) = match lido.contexto {
            Contexto::Contrato(contrato) => ("contract", contrato.implantacoes),
            Contexto::Mensagem(mensagem) => ("eip712", mensagem.implantacoes),
        };
        let escrever = |item: Implantacao| json!({"chainId": item.rede, "address": item.endereco.to_string().to_lowercase()});
        let lidas = implantacoes.map(|lista| lista.into_iter().map(escrever).collect::<Value>());
        let mut esperadas = json["context"][tipo].get("deployments").cloned();
        for item in esperadas
            .iter_mut()
            .filter_map(Value::as_array_mut)
            .flatten()
        {
            item["address"] = json!(item["address"].as_str().unwrap().to_lowercase());
        }
        assert_eq!(lidas, esperadas, "{nome}");
        let metadados = &json["metadata"];
        let dono = lido.metadados.dono.map(|dono| dono.to_string());
        assert_eq!(dono.as_deref(), metadados["owner"].as_str(), "{nome}");
        let contrato = lido.metadados.contrato.map(|contrato| contrato.to_string());
        assert_eq!(
            contrato.as_deref(),
            metadados["contractName"].as_str(),
            "{nome}"
        );
    }
}

#[test]
fn dominio_e_metadados_chegam_com_os_valores() {
    let amostra = amostra();
    let mut json = amostra["usd8-usd8boosterclaim.json"].clone();
    json["metadata"]["constants"] = json!({"a": "x", "b": -1, "c": true, "d": u64::MAX});
    json["context"]["eip712"]["domainSeparator"] = json!(B256::repeat_byte(7).to_string());
    let lido = ler(&json).unwrap();
    let Contexto::Mensagem(mensagem) = lido.contexto else {
        unreachable!("esperava mensagem");
    };
    let dominio = mensagem.dominio;
    assert_eq!(dominio.nome.as_deref(), Some("USD8Booster"));
    assert_eq!(dominio.versao.as_deref(), Some("1"));
    let implantacao = mensagem.implantacoes.unwrap()[0];
    assert_eq!(dominio.rede, Some(implantacao.rede));
    assert_eq!(dominio.contrato, Some(implantacao.endereco));
    assert_eq!(mensagem.separador, Some(B256::repeat_byte(7)));
    let esperadas = [
        Valor::Texto("x".into()),
        Valor::Inteiro(-1),
        Valor::Booleano(true),
        Valor::Inteiro(u64::MAX.into()),
    ];
    assert!(lido.metadados.constantes.into_values().eq(esperadas));
    let booster = &lido.metadados.enumeracoes["tokenId"]["1"];
    assert_eq!(booster.to_string(), "1% Cover Booster");

    let tether = &amostra["tether-receivewithauthorization-usdt0-flare.json"];
    let token = ler(tether).unwrap().metadados.token.unwrap();
    let nomes = (token.nome.to_string(), token.simbolo.to_string());
    assert_eq!(nomes, ("USD₮0".into(), "USDT0".into()));
    assert_eq!(token.casas, 6);

    let aave = ler(&amostra["aave-v4mainspoke.json"]).unwrap();
    let reserva = &aave.metadados.mapas["reserveToken"];
    assert_eq!(reserva.tipo_da_chave.as_deref(), Some("Reserve ID"));
    let usdc = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
    assert_eq!(reserva.valores["7"], Valor::Texto(usdc.into()));
}

#[test]
fn versao_exata_e_fabrica_sao_aceitas() {
    let mut json = amostra()["maya-mayachainrouter.json"].clone();
    json["$schema"] = json!("https://exemplo.test/erc7730-v2.10.3.schema.json");
    let contrato = json["context"]["contract"].take();
    let fabrica = json!({"deployments": contrato["deployments"], "deployEvent": "Novo(address)"});
    json["context"]["contract"] = json!({"factory": fabrica});
    let Contexto::Contrato(contrato) = ler(&json).unwrap().contexto else {
        unreachable!("esperava contrato");
    };
    assert_eq!(contrato.implantacoes, None);
    let fabrica = contrato.fabrica.unwrap();
    assert_eq!(fabrica.evento, "Novo(address)");
    assert_eq!(fabrica.implantacoes.len(), 1);
}

#[test]
fn toda_recusa_aponta_o_campo_e_o_motivo() {
    let amostra = amostra();
    let casos: Vec<Value> = serde_json::from_str(RECUSAS).unwrap();
    assert!(casos.len() >= 45);
    for caso in casos {
        let mut json = amostra[caso["arquivo"].as_str().unwrap()].clone();
        let (pai, chave) = caso["em"].as_str().unwrap().rsplit_once('/').unwrap();
        let pai = json.pointer_mut(pai).unwrap();
        match (caso.get("valor"), chave.parse::<usize>()) {
            (Some(valor), Ok(i)) if pai.is_array() => pai[i] = valor.clone(),
            (Some(valor), _) => pai[chave] = valor.clone(),
            (None, _) => assert!(pai.as_object_mut().unwrap().remove(chave).is_some()),
        }
        let erro = ler(&json).unwrap_err().to_string();
        let esperado = format!("descritor recusado em {}", caso["erro"].as_str().unwrap());
        assert_eq!(erro, esperado);
    }
}

#[test]
fn json_invalido_chave_repetida_e_tamanho_sao_recusados() {
    let invalido = Erro::JsonInvalido {
        linha: 1,
        coluna: 1,
    };
    assert_eq!(ler_descritor("}"), Err(invalido));
    let erro = ler_descritor(r#"{"display":1,"display":1}"#).unwrap_err();
    assert_eq!(
        erro.to_string(),
        "descritor recusado em descritor: chave repetida"
    );
    let no_limite = ler_descritor(&" ".repeat(LIMITE_DESCRITOR));
    assert!(matches!(no_limite, Err(Erro::JsonInvalido { .. })));
    let (bytes, limite) = (LIMITE_DESCRITOR + 1, LIMITE_DESCRITOR);
    let grande = Err(Erro::EntradaGrande { bytes, limite });
    assert_eq!(ler_descritor(&" ".repeat(bytes)), grande);
}
