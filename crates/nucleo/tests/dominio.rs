use alloy_primitives::{Address, Bytes, U256};
use nucleo::{Chamada, Confianca, Dados, Entrada, Erro, LIMITE_BYTES, Risco, Texto};

#[test]
fn limite_aceita_131072_bytes_e_recusa_um_a_mais() {
    assert_eq!(LIMITE_BYTES, 131_072);
    let ok_bytes = Bytes::from(vec![0xab; LIMITE_BYTES]);
    let ok_hex = format!("0x{}", "ab".repeat(LIMITE_BYTES));
    assert_eq!(Dados::try_from(ok_bytes).unwrap().bytes().len(), 131_072);
    assert_eq!(Dados::de_hex(&ok_hex).unwrap().bytes().len(), 131_072);

    let esperado = Err(Erro::EntradaGrande {
        bytes: 131_073,
        limite: 131_072,
    });
    let msg = "entrada com 131073 bytes passa do limite de 131072";
    let acima_bytes = Bytes::from(vec![0xab; LIMITE_BYTES + 1]);
    let acima_hex = format!("0x{}", "ab".repeat(LIMITE_BYTES + 1));
    for erro in [Dados::try_from(acima_bytes), Dados::de_hex(&acima_hex)] {
        assert_eq!(erro, esperado);
        assert_eq!(erro.unwrap_err().to_string(), msg);
    }
}

#[test]
fn hex_aceita_com_ou_sem_prefixo_e_caixa_mista() {
    let esperado = [0xab, 0xcd, 0xef];
    for texto in ["0xabcdef", "0xABCDEF", "abCdEf"] {
        assert_eq!(Dados::de_hex(texto).unwrap().bytes().as_ref(), &esperado);
    }
    assert!(Dados::de_hex("0x").unwrap().bytes().is_empty());
}

#[test]
fn hex_invalido_devolve_erro_proprio_e_posicao_original() {
    assert_eq!(Dados::de_hex(""), Err(Erro::EntradaVazia));
    assert_eq!(Dados::de_hex("0xabc"), Err(Erro::HexImpar));
    assert_eq!(Dados::de_hex("a"), Err(Erro::HexImpar));
    assert_eq!(
        Dados::de_hex("0xabzd"),
        Err(Erro::HexInvalido {
            caractere: 'z',
            posicao: 4
        })
    );
    assert_eq!(
        Dados::de_hex("abzd"),
        Err(Erro::HexInvalido {
            caractere: 'z',
            posicao: 2
        })
    );
}

#[test]
fn debug_de_entrada_mostra_so_o_tamanho_dos_dados() {
    let entrada = Entrada::Chamada {
        rede: Some(U256::from(1u64)),
        chamada: Chamada {
            destino: Address::ZERO,
            valor: U256::ZERO,
            dados: Dados::de_hex("0xdeadbeef").unwrap(),
        },
    };
    let saida = format!("{entrada:?}");
    assert!(saida.contains("Dados(4 bytes)"));
    assert!(!saida.to_ascii_lowercase().contains("deadbeef"));
    assert!(!saida.contains("222"));
}

#[test]
fn texto_mantem_acento_e_aspas_e_escapa_invisiveis() {
    let normal = Texto::novo("Ação \"direta\" 'sim'").unwrap();
    assert_eq!(normal.to_string(), "Ação \"direta\" 'sim'");
    for (bruto, proibido, escapado) in [
        ("a\u{202E}b", '\u{202E}', "\\u{202e}"),
        ("a\u{2800}b", '\u{2800}', "\\u{2800}"),
        ("a\nb", '\n', "\\n"),
    ] {
        let saida = Texto::novo(bruto).unwrap().to_string();
        assert!(!saida.contains(proibido) && saida.contains(escapado));
    }
    assert_eq!(Texto::novo(""), Err(Erro::TextoVazio));
    assert_eq!(Texto::novo("   \t\n"), Err(Erro::TextoVazio));
}

#[test]
fn ordem_de_risco_e_confianca() {
    let riscos = [Risco::Atencao, Risco::Perigo, Risco::SemAlerta];
    assert_eq!(riscos.into_iter().max(), Some(Risco::Perigo));
    let confiancas = [
        Confianca::DescritorOficial,
        Confianca::SeletorProvavel,
        Confianca::AbiConhecida,
        Confianca::Desconhecida,
    ];
    assert_eq!(confiancas.into_iter().min(), Some(Confianca::Desconhecida));
}
