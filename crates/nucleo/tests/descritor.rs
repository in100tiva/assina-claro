use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use alloy_primitives::B256;
use nucleo::{
    CampoDescrito, Contexto, Descritor, Erro, Exibicao, Implantacao, Item, LIMITE_DESCRITOR,
    Origem, Proposito, Texto, Valor, Visibilidade, ler_descritor,
};
use serde_json::{Value, json};

const RECUSAS: &str = include_str!("../../../fixtures/recusas/erc7730.json");
const FORMATOS: &str = include_str!("../../../fixtures/formatos/erc7730.json");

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

fn texto(bruto: &Value) -> Option<Texto> {
    Texto::novo(bruto.as_str()?).ok()
}

/// Compara o item lido com o JSON, buscando na definição o que a referência não diz.
fn conferir_item(item: &Item, json: &Value, definicoes: &Value) {
    let campo = match item {
        Item::Campo(campo) => campo,
        Item::Grupo {
            caminho,
            rotulo,
            iteracao,
            itens,
        } => {
            assert_eq!(caminho.as_deref(), json["path"].as_str());
            assert_eq!(*rotulo, texto(&json["label"]));
            assert_eq!(iteracao.is_some(), json["iteration"].is_string());
            return conferir_itens(itens, &json["fields"], definicoes);
        }
    };
    let nome = json["$ref"].as_str();
    let nome = nome.map(|nome| nome.replace("$.display.definitions.", ""));
    let modelo = nome.map_or(&Value::Null, |nome| &definicoes[nome]);
    let valor = |chave: &str| json.get(chave).unwrap_or(&modelo[chave]);
    let origem = match (&campo.origem, json.get("value")) {
        (Origem::Caminho(caminho), None) => Some(caminho.as_str()) == json["path"].as_str(),
        (Origem::Fixo(Valor::Texto(fixo)), Some(valor)) => valor == fixo,
        _ => false,
    };
    assert!(origem, "{json}");
    assert_eq!(campo.rotulo, texto(valor("label")));
    assert_eq!(campo.exibicao.is_some(), valor("format").is_string());
    assert_eq!(campo.separador, texto(valor("separator")));
    let esquema = campo.cifra.as_ref().map(|cifra| cifra.esquema.as_str());
    assert_eq!(esquema, valor("encryption")["scheme"].as_str());
    let (regra, opcoes) = match &campo.visibilidade {
        Visibilidade::Sempre => ("always", None),
        Visibilidade::Opcional => ("optional", None),
        Visibilidade::Nunca => ("never", None),
        Visibilidade::SeForaDe(opcoes) => ("ifNotIn", Some(opcoes)),
        Visibilidade::ExigirUmDe(opcoes) => ("mustMatch", Some(opcoes)),
    };
    let esperado = valor("visible");
    match opcoes {
        Some(opcoes) => {
            let lidas = opcoes.iter().map(|opcao| match opcao {
                Valor::Texto(texto) => json!(texto),
                Valor::Inteiro(numero) => json!(numero),
                Valor::Booleano(booleano) => json!(booleano),
            });
            assert_eq!(lidas.collect::<Value>(), esperado[regra]);
        }
        None => assert_eq!(esperado.as_str().unwrap_or("always"), regra),
    }
}

fn conferir_itens(itens: &[Item], json: &Value, definicoes: &Value) {
    let json = json.as_array().map(Vec::as_slice).unwrap_or_default();
    assert_eq!(itens.len(), json.len());
    for (item, json) in itens.iter().zip(json) {
        conferir_item(item, json, definicoes);
    }
}

#[test]
fn funcoes_e_campos_de_toda_a_amostra_sao_lidos() {
    for (nome, json) in amostra() {
        let formatos = ler(&json).unwrap().formatos;
        let exibicao = &json["display"];
        let definicoes = &exibicao["definitions"];
        let esperados = exibicao["formats"].as_object().unwrap();
        assert!(formatos.keys().eq(esperados.keys()), "{nome}");
        for (formato, esperado) in formatos.values().zip(esperados.values()) {
            let proposito = texto(&esperado["intent"]).map(Proposito::Frase);
            assert_eq!(Some(&formato.proposito), proposito.as_ref());
            assert_eq!(formato.frase, texto(&esperado["interpolatedIntent"]));
            conferir_itens(&formato.itens, &esperado["fields"], definicoes);
        }
    }
}

#[test]
fn referencia_completa_o_campo_e_copia_ate_o_limite() {
    let mut json = amostra()["maya-mayachainrouter.json"].clone();
    let referencia = "$.display.definitions.a";
    json["display"] = json!({
        "definitions": {"b": {"format": "nftName"}, "c": {"format": "calldata"}, "d": {"format": "date"}, "e": {"format": "unit"}, "g": {"format": "enum"}, "a": {"label": "A", "format": "tokenAmount", "params": {"tokenPath": "t", "chainId": 1, "threshold": "1", "message": "2"},
            "visible": {"mustMatch": [1]}, "separator": "S", "encryption": {"scheme": "z"}}},
        "formats": {"f(int8,int8)": {"intent": {"Ação": "Trocar"}, "fields": [
            {"path": "p", "$ref": referencia, "params": {"token": "0x00000000000000000000000000000000000000aa", "chainIdPath": "r", "message": "333"}},
            {"value": 7, "$ref": referencia, "label": "BB", "visible": "never", "separator": "TT", "encryption": {"scheme": "w"}},
            {"iteration": "sequential", "fields": []}]}}
    });
    let formato = ler(&json).unwrap().formatos["f(int8,int8)"].clone();
    let par = (Texto::novo("Ação").unwrap(), Texto::novo("Trocar").unwrap());
    assert_eq!(formato.proposito, Proposito::Lista(BTreeMap::from([par])));
    let esperado = [
        r#"Campo(CampoDescrito { origem: Caminho("p"), rotulo: Some(Texto(1 bytes)), exibicao: Some(QuantiaDeToken { token: Some(Fixo(0x00000000000000000000000000000000000000aa)), rede: Some(Caminho("r")), nativos: [], teto: Teto { valor: Some(1), mensagem: Some(Texto(3 bytes)) } }), visibilidade: ExigirUmDe([Inteiro(1)]), separador: Some(Texto(1 bytes)), cifra: Some(Cifra { esquema: "z", tipo: None, rotulo: None }) })"#,
        r#"Campo(CampoDescrito { origem: Fixo(Inteiro(7)), rotulo: Some(Texto(2 bytes)), exibicao: Some(QuantiaDeToken { token: Some(Caminho("t")), rede: Some(Fixo(1)), nativos: [], teto: Teto { valor: Some(1), mensagem: Some(Texto(1 bytes)) } }), visibilidade: Nunca, separador: Some(Texto(2 bytes)), cifra: Some(Cifra { esquema: "w", tipo: None, rotulo: None }) })"#,
        "Grupo { caminho: None, rotulo: None, iteracao: Some(UmaPorVez), itens: [] }",
    ];
    let itens = formato.itens.iter().map(|item| format!("{item:?}"));
    assert_eq!(itens.collect::<Vec<_>>(), esperado);

    json["display"]["definitions"]["a"]["params"]["message"] =
        json!("x".repeat(LIMITE_DESCRITOR / 2));
    let campo = json!({"path": "p", "$ref": referencia});
    json["display"]["formats"]["f(int8,int8)"]["fields"] = json!([campo]);
    assert!(ler(&json).is_ok());
    json["display"]["formats"]["f(int8,int8)"]["fields"] = json!([campo, campo]);
    let erro = ler(&json).unwrap_err().to_string();
    assert!(erro.ends_with("fields[1].$ref: referências demais"));

    json["metadata"]["constants"] = json!({"c": "x".repeat(LIMITE_DESCRITOR / 2)});
    let campo = json!({"value": "$.metadata.constants.c", "format": "raw"});
    let params = json!({"message": "$.metadata.constants.c"});
    json["display"]["definitions"] = json!({"a": {"format": "amount", "params": params}});
    json["display"]["formats"]["f(int8,int8)"]["fields"] = json!([campo, campo]);
    assert!(ler(&json).is_ok());
    json["display"]["formats"]["f(int8,int8)"]["fields"] = json!([campo, campo, campo]);
    let erro = ler(&json).unwrap_err().to_string();
    assert!(erro.ends_with("fields[2].value: constantes demais"));
}

/// O `Debug` de [`Texto`] só mostra o tamanho.
fn texto_do_formato(campo: &CampoDescrito) -> Option<&Texto> {
    match campo.exibicao.as_deref()? {
        Exibicao::Quantia(teto) | Exibicao::QuantiaDeToken { teto, .. } => teto.mensagem.as_ref(),
        Exibicao::Unidade { base, .. } => base.as_ref(),
        _ => None,
    }
}

#[test]
fn cada_formato_e_lido_ou_recusado_como_na_tabela() {
    let mut tabela: Value = serde_json::from_str(FORMATOS).unwrap();
    let casos = tabela["casos"].take();
    for caso in casos.as_array().unwrap() {
        let json = &mut tabela["descritor"];
        json["display"]["formats"]["f()"]["fields"][0] = caso["campo"].clone();
        let lido = match ler(json) {
            Ok(descritor) => match &descritor.formatos["f()"].itens[0] {
                Item::Campo(campo) => {
                    let texto = texto_do_formato(campo).map(Texto::to_string);
                    format!("{:?} {:?} {texto:?}", campo.origem, campo.exibicao)
                }
                grupo => unreachable!("{grupo:?}"),
            },
            Err(erro) => erro.to_string(),
        };
        assert_eq!(caso["lido"], lido, "{}", caso["campo"]);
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
