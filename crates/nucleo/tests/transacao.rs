// Transações geradas com `cast`, chave pública de teste do Anvil e destino fictício.
// Nonce 7, 1,5 ETH, gás 30 gwei, limite 60000 e gorjeta 1 gwei (fora da legada).

use alloy_primitives::{Address, Bytes, U256, address, b256, hex};
use nucleo::{
    Acesso, Chamada, Dados, Delegacao, Entrada, Envelope, Erro, Transacao, ler_transacao,
};

const LEGADO: &str = "f86c078506fc23ac0082ea6094000000000000000000000000000000000000dead8814d1120d7b160000806ea0771de607fbeb796a3b5576fa0c6d5fe7348d1858f591863ac6f3b35837a07b1ba0596a55aaf4bed048cdfadeb4cea4121c0622a77d0ab9dc2e6b8ecefca1d49a71";
const LEGADO_SEM_ASSINATURA: &str =
    "ec078506fc23ac0082ea6094000000000000000000000000000000000000dead8814d1120d7b16000080258080";
const LEGADO_SEM_REDE: &str = "f8b1078506fc23ac0082ea6094000000000000000000000000000000000000dead8814d1120d7b160000b844a9059cbb000000000000000000000000000000000000000000000000000000000000dead00000000000000000000000000000000000000000000000000000000000000051ca0d9f9bd1144e93b0654db9f37858de661de7be9e145a853ae4a8f2571716517eda026e53d9b20f9e8da6c24a2634a9d1d6a5dcfb94f68a90bda0b6c930b40a06868";
const EIP1559: &str = "02f8b80107843b9aca008506fc23ac0082ea6094000000000000000000000000000000000000dead8814d1120d7b160000b844a9059cbb000000000000000000000000000000000000000000000000000000000000dead0000000000000000000000000000000000000000000000000000000000000005c001a0d89a05fa150142516995a7189370c86d89fd09cc21aefea53ced47c03487890ca05a7dafe724abd9c5cbc473e189805a6afb2557d100c2d85c5ccd9aa2ae0e3756";
const EIP1559_CRIACAO: &str = "02de0107843b9aca008506fc23ac0082ea60808814d1120d7b160000826000c0";
const EIP7702: &str = "04f8d30107843b9aca008506fc23ac0082ea6094000000000000000000000000000000000000dead8814d1120d7b160000b844a9059cbb000000000000000000000000000000000000000000000000000000000000dead0000000000000000000000000000000000000000000000000000000000000005c0f85cf85a019400000000000000000000000000000000000000aa0880a0297defaa8f41da2cf4ce02c063eb5b2bf06f11c24b8951ddb7e1e061ce821f7aa0476af1411def3e1b7a884fc163461b57f9c10631acbf5a7e88c8a1b4cf23589e";

const DEST: Address = address!("0x000000000000000000000000000000000000dead");
const DEL: Address = address!("0x00000000000000000000000000000000000000aa");
const VAL: u128 = 1_500_000_000_000_000_000;
const ETH: &str = "1.500000000000000000";

fn ler(h: &str) -> Result<Transacao, Erro> {
    ler_transacao(&Dados::de_hex(h)?)
}

fn trocar(s: &str, de: &str, para: &str) -> Result<String, &'static str> {
    s.contains(de)
        .then(|| s.replacen(de, para, 1))
        .ok_or("ausente")
}

fn sem_sig(h: &str) -> Result<(), String> {
    let txt = format!("{:?}", ler(h).map_err(|e| e.to_string())?).to_ascii_lowercase();
    let n = h.len();
    for p in [&h[n - 130..n - 66], &h[n - 64..]] {
        let dec = U256::from_str_radix(p, 16).map_err(|e| e.to_string())?;
        if txt.contains(p) || txt.contains(&dec.to_string()) {
            return Err("assinatura vazou".into());
        }
    }
    Ok(())
}

#[test]
fn legado_assinada_e_aberta_dao_a_mesma_entrada_com_rede_37() {
    let (a, b) = (ler(LEGADO).unwrap(), ler(LEGADO_SEM_ASSINATURA).unwrap());
    assert!(a.assinada && !b.assinada && a.envelope == Envelope::Legado);
    assert_eq!((a.nonce, a.limite_de_gas), (7, 60_000));
    assert_eq!(a.preco_maximo_do_gas, 30_000_000_000);
    assert_eq!((a.gorjeta_maxima, a.valor_em_eth().as_str()), (None, ETH));
    let dados = Dados::de_hex("0x").unwrap();
    let chamada = Chamada {
        destino: DEST,
        valor: U256::from(VAL),
        dados,
    };
    let esp = Entrada::Chamada {
        rede: Some(U256::from(37)),
        chamada,
    };
    assert!(a.entrada == b.entrada && a.entrada == esp);
    let s = ler(LEGADO_SEM_REDE).unwrap();
    assert!(s.assinada && matches!(s.entrada, Entrada::Chamada { rede: None, .. }));
}

#[test]
fn eip1559_le_campos_e_valor_em_eth() {
    let tx = ler(EIP1559).unwrap();
    assert!(tx.assinada && tx.acessos.is_empty() && tx.delegacoes.is_empty());
    assert_eq!(
        (tx.envelope, tx.nonce, tx.limite_de_gas),
        (Envelope::Eip1559, 7, 60_000)
    );
    assert_eq!(tx.preco_maximo_do_gas, 30_000_000_000);
    assert_eq!(tx.gorjeta_maxima, Some(1_000_000_000));
    assert_eq!(tx.valor_em_eth(), ETH);
    let v = U256::from(VAL);
    let Entrada::Chamada { rede, chamada: c } = tx.entrada else {
        return assert_eq!(tx.envelope, Envelope::Legado);
    };
    assert_eq!((rede, c.destino, c.valor), (Some(U256::from(1)), DEST, v));
    assert_eq!(c.dados.bytes().len(), 68);
}

#[test]
fn criacao_de_contrato_preserva_rede_valor_e_codigo() {
    let tx = ler(EIP1559_CRIACAO).unwrap();
    assert_eq!((tx.envelope, tx.assinada), (Envelope::Eip1559, false));
    assert_eq!(tx.valor_em_eth(), ETH);
    let codigo = Dados::de_hex("0x6000").unwrap();
    let (rede, valor) = (Some(U256::from(1)), U256::from(VAL));
    assert_eq!(
        tx.entrada,
        Entrada::Criacao {
            rede,
            valor,
            codigo
        }
    );
}

#[test]
fn lista_de_acesso_expoe_endereco_e_chaves() {
    let c = b256!("0x0000000000000000000000000000000000000000000000000000000000000001");
    let cab = trocar(EIP1559_CRIACAO, "02de", "02f857").unwrap();
    let tx = ler(&format!(
        "{}f838f794{DEST:x}e1a0{c:x}",
        &cab[..cab.len() - 2]
    ))
    .unwrap();
    let esp = Acesso {
        endereco: DEST,
        chaves: vec![c],
    };
    assert_eq!(tx.acessos, vec![esp]);
}

#[test]
fn eip7702_le_autorizacao_com_rede_e_para_qualquer_rede() {
    let tx = ler(EIP7702).unwrap();
    assert_eq!((tx.envelope, tx.assinada), (Envelope::Eip7702, false));
    let aut = |rede: Option<u64>| Delegacao {
        rede: rede.map(U256::from),
        delegado: DEL,
        nonce: 8,
    };
    assert_eq!(tx.delegacoes, vec![aut(Some(1))]);
    let livre = ler(&trocar(EIP7702, "f85cf85a01", "f85cf85a80").unwrap()).unwrap();
    assert_eq!(livre.delegacoes, vec![aut(None)]);
}

#[test]
fn assinatura_nao_aparece_no_debug_nem_em_hex_nem_em_decimal() {
    for h in [LEGADO, EIP1559, EIP7702] {
        sem_sig(h).unwrap();
    }
}

#[test]
fn recusa_prefixos_e_mensagens_esperadas() {
    let casos = [
        (
            "01c0",
            Erro::TipoNaoSuportado(1),
            "transação do tipo 1 ainda não é suportada",
        ),
        (
            "03c0",
            Erro::TipoNaoSuportado(3),
            "transação do tipo 3 ainda não é suportada",
        ),
        (
            "05c0",
            Erro::TipoDesconhecido(5),
            "tipo de transação 5 desconhecido",
        ),
        ("a9059cbb", Erro::NaoETransacao, "isto não é uma transação"),
        ("0x", Erro::EntradaVazia, "entrada vazia"),
    ];
    for (h, erro, msg) in casos {
        let e = ler(h).unwrap_err();
        assert_eq!((e.to_string(), e), (msg.into(), erro));
    }
}

#[test]
fn recusa_transacao_truncada_e_sobra_no_fim() {
    let mut b = hex::decode(EIP1559).unwrap();
    let t = Dados::try_from(Bytes::from(b[..b.len() - 1].to_vec())).unwrap();
    assert_eq!(ler_transacao(&t), Err(Erro::TransacaoTruncada));
    b.push(0);
    let s = Dados::try_from(Bytes::from(b)).unwrap();
    assert_eq!(ler_transacao(&s), Err(Erro::SobraNoFim { bytes: 1 }));
}

#[test]
fn recusa_assinatura_invalida_campo_extra_nonce_longo_e_7702_vazia() {
    let base = trocar(EIP1559, "02f8b8", "02f898").unwrap();
    let n = EIP1559.len();
    let (r, s) = (&EIP1559[n - 132..n - 66], &EIP1559[n - 66..]);
    for inv in [
        trocar(&base, r, "80").unwrap(),
        trocar(&base, s, "80").unwrap(),
        trocar(LEGADO, "806ea0", "801da0").unwrap(),
        trocar(EIP1559, "c001a0", "c002a0").unwrap(),
        format!("{}80", trocar(EIP1559, "02f8b8", "02f8b9").unwrap()),
        trocar(EIP1559, "02f8b80107", "02f8b80100").unwrap(),
    ] {
        assert_eq!(ler(&inv), Err(Erro::TransacaoInvalida));
    }
    let idx = EIP7702.find("f85cf85a").unwrap();
    let cab = trocar(&EIP7702[..idx], "04f8d3", "04f876").unwrap();
    assert_eq!(ler(&format!("{cab}c0")), Err(Erro::SemDelegacao));
}

#[test]
fn aceita_campos_de_assinatura_zerados_e_recusa_paridade_isolada() {
    let lz = ler(&trocar(LEGADO_SEM_ASSINATURA, "80258080", "80808080").unwrap()).unwrap();
    assert!(!lz.assinada && matches!(lz.entrada, Entrada::Chamada { rede: None, .. }));
    let cab = trocar(EIP1559_CRIACAO, "02de", "02e1").unwrap();
    assert!(!ler(&format!("{cab}808080")).unwrap().assinada);
    assert_eq!(ler(&format!("{cab}018080")), Err(Erro::TransacaoInvalida));
}
