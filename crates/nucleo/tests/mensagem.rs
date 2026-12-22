use std::fs;
use std::path::Path;

use alloy_dyn_abi::DynSolValue;
use alloy_primitives::{Address, B256, U256, address, b256};
use nucleo::{Alerta, Entrada, Erro, LIMITE_BYTES, ler_mensagem};
use serde_json::{Map, Value, json};

const MAIL: &str = include_str!("../../../fixtures/mensagens/eip712-mail.json");
const RECUSAS: &str = include_str!("../../../fixtures/recusas/eip712.json");

fn mensagem_base() -> Value {
    let raiz: Value = serde_json::from_str(MAIL).unwrap_or_default();
    raiz["mensagem"].clone()
}

fn aplicar_trocas(base: &mut Value, trocas: &Map<String, Value>) {
    for (ponteiro, novo) in trocas {
        let Some((pai, chave)) = ponteiro.rsplit_once('/') else {
            unreachable!("ponteiro inválido: {ponteiro}");
        };
        let Some(alvo) = base.pointer_mut(pai).and_then(Value::as_object_mut) else {
            unreachable!("pai inexistente: {pai}");
        };
        if novo.is_null() {
            alvo.remove(chave);
        } else {
            alvo.insert(chave.into(), novo.clone());
        }
    }
}

#[test]
fn toda_mensagem_do_acervo_da_o_hash_esperado_sem_alerta() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mensagens");
    let entradas = fs::read_dir(&dir).unwrap();
    let mut total = 0;
    for entrada in entradas {
        let caminho = entrada.unwrap().path();
        let texto = fs::read_to_string(&caminho).unwrap();
        let fixture: Value = serde_json::from_str(&texto).unwrap();
        let esperado: B256 = fixture["leitura"]["hash"]
            .as_str()
            .unwrap()
            .parse()
            .unwrap();
        let lida = ler_mensagem(&fixture["mensagem"].to_string()).unwrap();
        assert_eq!(lida.alertas, vec![]);
        let Entrada::Mensagem { hash, .. } = lida.entrada else {
            unreachable!("esperava Entrada::Mensagem");
        };
        assert_eq!(hash, esperado, "{}", caminho.display());
        total += 1;
    }
    assert!(total >= 2);
}

#[test]
fn exemplo_da_eip_expoe_rede_contrato_e_conteudo_sem_vazar_no_debug() {
    let lida = ler_mensagem(&mensagem_base().to_string()).unwrap();
    let esperado = address!("0xCcCCccccCCCCcCCCCCCcCcCccCcCCCcCcccccccC");
    let Entrada::Mensagem { rede, contrato, .. } = lida.entrada else {
        unreachable!("esperava Entrada::Mensagem");
    };
    assert_eq!(rede, Some(U256::from(1)));
    assert_eq!(contrato, Some(esperado));
    let Some((nome, campos, valores)) = lida.conteudo.as_custom_struct() else {
        unreachable!("conteúdo deveria ser struct");
    };
    assert_eq!(nome, "Mail");
    let pos = campos.iter().position(|c| c == "contents").unwrap();
    assert_eq!(
        valores.get(pos),
        Some(&DynSolValue::String("Hello, Bob!".into()))
    );
    assert!(!format!("{lida:?}").contains("Bob"));
}

#[test]
fn dominio_em_outra_ordem_segue_o_tipo_declarado() {
    let mut msg = mensagem_base();
    msg["types"]["EIP712Domain"] = json!([
        {"name": "version", "type": "string"},
        {"name": "name", "type": "string"},
        {"name": "chainId", "type": "uint256"},
        {"name": "verifyingContract", "type": "address"}
    ]);
    let lida = ler_mensagem(&msg.to_string()).unwrap();
    let esperado = b256!("0x6b87af0a03ae5fbb157d4a8a9e8e2e128e5723a920976b6c6706a93e007a265b");
    let Entrada::Mensagem { hash, .. } = lida.entrada else {
        unreachable!("esperava Entrada::Mensagem");
    };
    assert_eq!(hash, esperado);
}

#[test]
fn dominio_sem_rede_ou_com_contrato_zero_gera_alertas() {
    let mut so_nome = mensagem_base();
    so_nome["types"]["EIP712Domain"] = json!([{"name": "name", "type": "string"}]);
    so_nome["domain"] = json!({"name": "Ether Mail"});
    let lida = ler_mensagem(&so_nome.to_string()).unwrap();
    assert_eq!(lida.alertas, vec![Alerta::SemRede, Alerta::SemContrato]);

    let mut contrato_zero = mensagem_base();
    contrato_zero["domain"]["verifyingContract"] = json!(Address::ZERO.to_string());
    let lida = ler_mensagem(&contrato_zero.to_string()).unwrap();
    assert_eq!(lida.alertas, vec![Alerta::SemContrato]);
    let mut rede_zero = mensagem_base();
    rede_zero["domain"]["chainId"] = json!(0);
    let lida = ler_mensagem(&rede_zero.to_string()).unwrap();
    assert_eq!(lida.alertas, vec![Alerta::SemRede]);
}

#[test]
fn todo_caso_de_recusas_falha_no_campo_certo_sem_repetir_valor() {
    let casos: Vec<(String, Map<String, Value>)> = serde_json::from_str(RECUSAS).unwrap();
    assert!(casos.len() >= 20);
    for (campo, trocas) in casos {
        let mut msg = mensagem_base();
        aplicar_trocas(&mut msg, &trocas);
        let erro = ler_mensagem(&msg.to_string()).unwrap_err().to_string();
        assert!(
            erro.starts_with(&format!("mensagem recusada em {campo}: ")),
            "esperava {campo}, veio {erro}"
        );
        assert!(!erro.contains("cafe"), "valor vazou no erro: {erro}");
    }
}

#[test]
fn json_invalido_chave_repetida_escape_e_limite_de_tamanho() {
    for invalido in ["", "{", "{} {}"] {
        assert!(matches!(
            ler_mensagem(invalido),
            Err(Erro::JsonInvalido { .. })
        ));
    }
    for repetida in [
        r#"{"a":1,"a":1}"#,
        r#"{"a":1,"\u0061":1}"#,
        r#"[{"a":{"b":1},"a":"\":"}]"#,
    ] {
        let erro = ler_mensagem(repetida).unwrap_err().to_string();
        assert_eq!(erro, "mensagem recusada em mensagem: chave repetida");
    }
    let mut com_escape = mensagem_base();
    com_escape["message"]["contents"] = json!(r#"a": \": b"#);
    assert!(ler_mensagem(&com_escape.to_string()).is_ok());

    let grande = " ".repeat(LIMITE_BYTES + 1);
    assert_eq!(
        ler_mensagem(&grande),
        Err(Erro::EntradaGrande {
            bytes: LIMITE_BYTES + 1,
            limite: LIMITE_BYTES,
        })
    );
}
