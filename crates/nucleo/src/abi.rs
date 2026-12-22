use alloc::vec::Vec;
use core::fmt;

use alloy_dyn_abi::{DynSolValue, Error as ErroAbi, JsonAbiExt};
use alloy_json_abi::{Function, Param};
use alloy_sol_types::{Error as ErroSol, abi::AbiDecoderConfig};

use crate::{Confianca, Dados, Erro, mensagem::tipo_canonico};

const MAX_ASSINATURA: usize = 2048;
const MAX_PROFUNDIDADE: usize = 16;
const MAX_ITENS: usize = 4096;
/// Ponteiros repetidos fazem poucos KB virarem centenas de MB; 128 KiB honestos usam até 3 MiB.
const MAX_MEMORIA: usize = 8 * 1024 * 1024;

/// Função e argumentos lidos dos dados de uma chamada.
#[derive(Clone, PartialEq)]
pub struct ChamadaLida {
    pub funcao: Function,
    pub argumentos: Vec<DynSolValue>,
    /// De onde veio a assinatura. Funções diferentes podem ter o mesmo seletor.
    pub confianca: Confianca,
}

/// Sem os valores: um argumento pode ser uma assinatura e não deve parar em log.
impl fmt::Debug for ChamadaLida {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (nome, total) = (&self.funcao.name, self.argumentos.len());
        write!(f, "ChamadaLida({nome}, {total} argumentos)")
    }
}

/// Lê os argumentos pela assinatura, como `transfer(address to,uint256 value)`.
///
/// Só aceita a codificação padrão da ABI: o que não puder ser explicado byte a byte é erro.
pub fn decodificar(
    assinatura: &str,
    confianca: Confianca,
    dados: &Dados,
) -> Result<ChamadaLida, Erro> {
    if assinatura.len() > MAX_ASSINATURA {
        return Err(Erro::AssinaturaInvalida);
    }
    let funcao = ler_funcao(assinatura).ok_or(Erro::AssinaturaInvalida)?;
    let (seletor, corpo) = dados
        .bytes()
        .split_first_chunk::<4>()
        .ok_or(Erro::SemSeletor)?;
    if funcao.selector() != *seletor {
        return Err(Erro::SeletorDiferente);
    }
    let limites = AbiDecoderConfig::new()
        .validate(true)
        .recursion_limit(MAX_PROFUNDIDADE)
        .memory_limit(MAX_MEMORIA);
    let argumentos = funcao
        .abi_decode_input_with_config(corpo, limites)
        .map_err(traduzir)?;
    if contar(&argumentos) > MAX_ITENS {
        return Err(Erro::ArgumentosDemais);
    }
    // Recodificar acusa sobra, preenchimento sujo e ponteiros fora de ordem.
    let padrao = funcao.abi_encode_input_raw(&argumentos).map_err(traduzir)?;
    match corpo.strip_prefix(padrao.as_slice()) {
        Some([]) => Ok(ChamadaLida {
            funcao,
            argumentos,
            confianca,
        }),
        Some(sobra) => Err(Erro::SobraNoFim { bytes: sobra.len() }),
        None => Err(Erro::NaoCanonico),
    }
}

/// O Alloy lê `Foo.Bar` como `uint8` e calcula o seletor de `uint08` sem corrigir: os dois levariam
/// a outra função.
pub(crate) fn ler_funcao(assinatura: &str) -> Option<Function> {
    let funcao = Function::parse(assinatura).ok()?;
    (!assinatura.contains('.') && funcao.inputs.iter().all(canonico)).then_some(funcao)
}

fn canonico(tipo: &Param) -> bool {
    let tupla = !tipo.components.is_empty();
    let aceito = |base: &str| base == "function" || (tupla && base == "tuple");
    tipo_canonico(&tipo.ty, aceito) && tipo.components.iter().all(canonico)
}

/// O erro do Alloy repete os dados recebidos; o nosso guarda só o motivo.
fn traduzir(erro: ErroAbi) -> Erro {
    match erro {
        ErroAbi::SolTypes(ErroSol::Overrun) => Erro::DadosTruncados,
        ErroAbi::SolTypes(ErroSol::RecursionLimitExceeded(_) | ErroSol::MemoryLimitExceeded(_)) => {
            Erro::ArgumentosDemais
        }
        ErroAbi::TypeParser(_) => Erro::AssinaturaInvalida,
        _ => Erro::ArgumentosInvalidos,
    }
}

fn contar(valores: &[DynSolValue]) -> usize {
    valores
        .iter()
        .map(|valor| match valor {
            DynSolValue::Array(itens)
            | DynSolValue::FixedArray(itens)
            | DynSolValue::Tuple(itens) => 1 + contar(itens),
            _ => 1,
        })
        .sum()
}
