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
    let acima = (
        Bytes::from(vec![0xab; LIMITE_BYTES + 1]),
        format!("0x{}", "ab".repeat(LIMITE_BYTES + 1)),
    );
    for erro in [Dados::try_from(acima.0), Dados::de_hex(&acima.1)] {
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
    for (texto, posicao) in [("0xabzd", 4), ("abzd", 2)] {
        assert_eq!(
            Dados::de_hex(texto),
            Err(Erro::HexInvalido {
                caractere: 'z',
                posicao
            })
        );
    }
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
fn texto_escapa_oito_brancos_e_omite_conteudo_no_debug() {
    for c in "\u{115F}\u{1160}\u{2800}\u{3164}\u{FFA0}\u{13441}\u{13442}\u{1D159}".chars() {
        let texto = Texto::novo(&format!("USDC{c}")).unwrap();
        assert_eq!(texto.to_string(), format!("USDC\\u{{{:x}}}", c as u32));
        assert!(!format!("{texto:?}").contains("USDC"));
    }
}

#[test]
fn ordem_de_risco_e_confianca() {
    use Confianca::{AbiConhecida, Desconhecida, DescritorOficial, SeletorProvavel};
    use Risco::{Atencao, Perigo, SemAlerta};
    assert_eq!([Atencao, Perigo, SemAlerta].into_iter().max(), Some(Perigo));
    let c = [
        DescritorOficial,
        SeletorProvavel,
        AbiConhecida,
        Desconhecida,
    ];
    assert_eq!(c.into_iter().min(), Some(Desconhecida));
}
