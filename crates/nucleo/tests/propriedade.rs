use alloy_dyn_abi::{DynSolType, DynSolValue};
use alloy_primitives::{Bytes, keccak256};
use nucleo::{Confianca, Dados, Erro, LIMITE_BYTES, decodificar};
use proptest::{collection::vec, prelude::*};

fn tipo() -> impl Strategy<Value = DynSolType> {
    let simples = prop_oneof![
        Just(DynSolType::Bool),
        Just(DynSolType::Address),
        Just(DynSolType::Bytes),
        Just(DynSolType::String),
        (1usize..=32).prop_map(|bytes| DynSolType::Uint(bytes * 8)),
        (1usize..=32).prop_map(|bytes| DynSolType::Int(bytes * 8)),
        (1usize..=32).prop_map(DynSolType::FixedBytes),
    ];
    simples.prop_recursive(3, 12, 3, |interno| {
        prop_oneof![
            interno
                .clone()
                .prop_map(|item| DynSolType::Array(Box::new(item))),
            (interno.clone(), 1usize..4)
                .prop_map(|(item, n)| DynSolType::FixedArray(Box::new(item), n)),
            vec(interno, 1..4).prop_map(DynSolType::Tuple),
        ]
    })
}

proptest! {
    #[test]
    fn decodificar_devolve_o_que_foi_codificado(
        (tipos, valores) in vec(tipo(), 0..4).prop_flat_map(|tipos| {
            let valores: Vec<_> = tipos.iter().map(DynSolType::value_strategy).collect();
            (Just(tipos), valores)
        }),
        sobra in 1usize..40,
    ) {
        let nomes: Vec<_> = tipos.iter().map(|tipo| tipo.sol_type_name().into_owned()).collect();
        // O Alloy escreve tupla de um item como `(T,)`; a assinatura da ABI não tem essa vírgula.
        let assinatura = format!("f({})", nomes.join(",").replace(",)", ")"));
        let mut calldata = keccak256(&assinatura)[..4].to_vec();
        calldata.extend(DynSolValue::Tuple(valores.clone()).abi_encode_params());
        // Acima disso o núcleo recusa pelos limites de tamanho e de quantidade, testados à parte.
        prop_assume!(calldata.len() < LIMITE_BYTES / 2);
        let ler = |bytes: Vec<u8>| {
            decodificar(&assinatura, Confianca::AbiConhecida, &Dados::try_from(Bytes::from(bytes))?)
        };
        let lida = ler(calldata.clone());
        prop_assert_eq!(lida.map(|lida| lida.argumentos), Ok(valores), "{}", assinatura);
        calldata.resize(calldata.len() + sobra, 0);
        prop_assert_eq!(ler(calldata).unwrap_err(), Erro::SobraNoFim { bytes: sobra });
    }
}
