//! Como cada alvo entrega os bytes ao núcleo. Os casos guardados passam pelas mesmas funções.

use alloy_json_abi::Function;
use alloy_primitives::Bytes;
use nucleo::{Confianca, Dados, decodificar, ler_mensagem, ler_transacao};

/// A primeira linha é a assinatura da função e o resto são os argumentos. O seletor é calculado
/// aqui, porque o fuzzer não acertaria um hash por tentativa.
pub fn calldata(entrada: &[u8]) {
    let fim = entrada.iter().position(|byte| *byte == b'\n');
    let (assinatura, argumentos) = entrada.split_at(fim.unwrap_or(entrada.len()));
    let assinatura = String::from_utf8_lossy(assinatura);
    // O núcleo recusa assinatura maior antes de ler; aqui o Alloy leria inteira.
    let seletor = if assinatura.len() > 2048 {
        [0; 4]
    } else {
        Function::parse(&assinatura).map_or([0; 4], |funcao| funcao.selector().0)
    };
    let dados = [&seletor, argumentos.get(1..).unwrap_or_default()].concat();
    if let Ok(dados) = Dados::try_from(Bytes::from(dados)) {
        let _ = decodificar(&assinatura, Confianca::AbiConhecida, &dados);
    }
}

pub fn transacao(entrada: &[u8]) {
    if let Ok(dados) = Dados::try_from(Bytes::copy_from_slice(entrada)) {
        let _ = ler_transacao(&dados);
    }
}

pub fn mensagem(entrada: &[u8]) {
    let _ = ler_mensagem(&String::from_utf8_lossy(entrada));
}
