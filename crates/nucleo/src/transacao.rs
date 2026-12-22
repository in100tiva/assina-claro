use alloc::{string::String, vec::Vec};

use alloy_primitives::{Address, B256, Bytes, TxKind, U256, utils::format_ether};
use alloy_rlp::{Decodable, Error as ErroRlp, Header};

use crate::{Chamada, Dados, Entrada, Erro};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Envelope {
    Legado,
    Eip1559,
    Eip7702,
}

/// Transação sem a assinatura, que é lida só para conferir o formato e descartada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transacao {
    pub envelope: Envelope,
    pub entrada: Entrada,
    pub delegacoes: Vec<Delegacao>,
    pub acessos: Vec<Acesso>,
    pub nonce: u64,
    pub limite_de_gas: u64,
    /// Em wei por unidade de gás.
    pub preco_maximo_do_gas: u128,
    /// Em wei por unidade de gás. O envelope legado não tem.
    pub gorjeta_maxima: Option<u128>,
    /// Havia uma assinatura. Se ela é válida, não foi conferido.
    pub assinada: bool,
}

impl Transacao {
    /// Valor enviado, em ETH, com as 18 casas.
    pub fn valor_em_eth(&self) -> String {
        match &self.entrada {
            Entrada::Chamada { chamada, .. } => format_ether(chamada.valor),
            Entrada::Criacao { valor, .. } => format_ether(*valor),
            Entrada::Mensagem { .. } => format_ether(U256::ZERO),
        }
    }
}

/// Autorização do EIP-7702: a conta passa a executar o código de `delegado`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delegacao {
    /// Sem rede, vale em qualquer uma.
    pub rede: Option<U256>,
    pub delegado: Address,
    pub nonce: u64,
}

/// Item da lista de acesso do EIP-2930.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acesso {
    pub endereco: Address,
    pub chaves: Vec<B256>,
}

/// Lê a transação inteira, assinada ou não, nos envelopes legado, EIP-1559 e EIP-7702.
pub fn ler_transacao(dados: &Dados) -> Result<Transacao, Erro> {
    let bytes: &[u8] = dados.bytes();
    let (envelope, mut resto) = match bytes.split_first() {
        None => return Err(Erro::EntradaVazia),
        Some((0xc0..=0xfe, _)) => (Envelope::Legado, bytes),
        Some((2, resto)) => (Envelope::Eip1559, resto),
        Some((4, resto)) => (Envelope::Eip7702, resto),
        Some((tipo @ (1 | 3), _)) => return Err(Erro::TipoNaoSuportado(*tipo)),
        Some((tipo @ 0..=0x7f, _)) => return Err(Erro::TipoDesconhecido(*tipo)),
        Some(_) => return Err(Erro::NaoETransacao),
    };
    let campos = Header::decode_bytes(&mut resto, true).map_err(|erro| match erro {
        ErroRlp::InputTooShort => Erro::TransacaoTruncada,
        _ => Erro::TransacaoInvalida,
    })?;
    if !resto.is_empty() {
        return Err(Erro::SobraNoFim { bytes: resto.len() });
    }
    let transacao = ler_campos(envelope, campos).map_err(|_| Erro::TransacaoInvalida)?;
    if envelope == Envelope::Eip7702 && transacao.delegacoes.is_empty() {
        return Err(Erro::SemDelegacao);
    }
    Ok(transacao)
}

fn ler_campos(envelope: Envelope, mut campos: &[u8]) -> alloy_rlp::Result<Transacao> {
    let c = &mut campos;
    let legado = envelope == Envelope::Legado;

    let mut rede = if legado { None } else { Some(U256::decode(c)?) };
    let nonce = u64::decode(c)?;
    let gorjeta_maxima = if legado { None } else { Some(u128::decode(c)?) };
    let preco_maximo_do_gas = u128::decode(c)?;
    let limite_de_gas = u64::decode(c)?;
    let destino = match envelope {
        Envelope::Eip7702 => TxKind::Call(Address::decode(c)?),
        _ => TxKind::decode(c)?,
    };
    let valor = U256::decode(c)?;
    let conteudo = Bytes::decode(c)?;
    let acessos = if legado {
        Vec::new()
    } else {
        ler_lista(c, ler_acesso)?
    };
    let delegacoes = match envelope {
        Envelope::Eip7702 => ler_lista(c, ler_delegacao)?,
        _ => Vec::new(),
    };

    let mut assinada = false;
    if !c.is_empty() {
        let v = U256::decode(c)?;
        let (r, s) = (U256::decode(c)?, U256::decode(c)?);
        // EIP-155: a legada sem assinatura leva a rede no lugar de `v`, e zero em `r` e `s`.
        // Geth e ethereumjs põem zero nos três quando ainda não há assinatura.
        assinada = !(r.is_zero() && s.is_zero() && (legado || v.is_zero()));
        if assinada && (r.is_zero() || s.is_zero()) {
            return Err(ErroRlp::Custom("assinatura pela metade"));
        }
        if legado {
            rede = if assinada {
                rede_da_assinatura(v)?
            } else {
                (!v.is_zero()).then_some(v)
            };
        } else if v > U256::ONE {
            return Err(ErroRlp::Custom("paridade fora de 0 e 1"));
        }
    }
    fim(c)?;

    let conteudo =
        Dados::try_from(conteudo).map_err(|_| ErroRlp::Custom("dados acima do limite"))?;
    let entrada = match destino {
        TxKind::Call(destino) => Entrada::Chamada {
            rede,
            chamada: Chamada {
                destino,
                valor,
                dados: conteudo,
            },
        },
        TxKind::Create => Entrada::Criacao {
            rede,
            valor,
            codigo: conteudo,
        },
    };
    Ok(Transacao {
        envelope,
        entrada,
        delegacoes,
        acessos,
        nonce,
        limite_de_gas,
        preco_maximo_do_gas,
        gorjeta_maxima,
        assinada,
    })
}

/// EIP-155: `v` é 27 ou 28 sem rede, ou `rede * 2 + 35` (ou 36) com ela.
fn rede_da_assinatura(v: U256) -> alloy_rlp::Result<Option<U256>> {
    if v == U256::from(27) || v == U256::from(28) {
        return Ok(None);
    }
    let dobro = v
        .checked_sub(U256::from(35))
        .ok_or(ErroRlp::Custom("v da assinatura inválido"))?;
    Ok(Some(dobro >> 1))
}

fn ler_lista<T>(
    c: &mut &[u8],
    ler_item: fn(&mut &[u8]) -> alloy_rlp::Result<T>,
) -> alloy_rlp::Result<Vec<T>> {
    let mut lista = Header::decode_bytes(c, true)?;
    let mut itens = Vec::new();
    while !lista.is_empty() {
        let mut item = Header::decode_bytes(&mut lista, true)?;
        itens.push(ler_item(&mut item)?);
        fim(item)?;
    }
    Ok(itens)
}

fn ler_acesso(item: &mut &[u8]) -> alloy_rlp::Result<Acesso> {
    Ok(Acesso {
        endereco: Address::decode(item)?,
        chaves: Vec::decode(item)?,
    })
}

fn ler_delegacao(item: &mut &[u8]) -> alloy_rlp::Result<Delegacao> {
    let rede = U256::decode(item)?;
    let delegacao = Delegacao {
        rede: (!rede.is_zero()).then_some(rede),
        delegado: Address::decode(item)?,
        nonce: u64::decode(item)?,
    };
    // Assinatura da autorização: paridade, `r` e `s`, lidos e descartados.
    u8::decode(item)?;
    U256::decode(item)?;
    U256::decode(item)?;
    Ok(delegacao)
}

fn fim(resto: &[u8]) -> alloy_rlp::Result<()> {
    if resto.is_empty() {
        Ok(())
    } else {
        Err(ErroRlp::UnexpectedLength)
    }
}
