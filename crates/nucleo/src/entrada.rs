use core::fmt;

use alloy_primitives::{Address, B256, Bytes, U256, hex};

use crate::Erro;

/// 128 KiB, o mesmo teto de transação do pool do geth (`txMaxSize`).
pub const LIMITE_BYTES: usize = 128 * 1024;

/// Bytes vindos de fora, sempre dentro de [`LIMITE_BYTES`].
#[derive(Clone, PartialEq, Eq)]
pub struct Dados(Bytes);

impl Dados {
    /// Lê hexadecimal com ou sem `0x`. `0x` sozinho é dado vazio; texto vazio é erro.
    pub fn de_hex(texto: &str) -> Result<Self, Erro> {
        if texto.is_empty() {
            return Err(Erro::EntradaVazia);
        }
        let digitos = texto.strip_prefix("0x").unwrap_or(texto);
        conferir_tamanho(digitos.len().div_ceil(2))?;
        let invalido = digitos.char_indices().find(|(_, c)| !c.is_ascii_hexdigit());
        if let Some((i, caractere)) = invalido {
            let posicao = texto.len() - digitos.len() + i;
            return Err(Erro::HexInvalido { caractere, posicao });
        }
        // Só com dígitos válidos, a única falha que resta é a quantidade ímpar.
        let bytes = hex::decode(digitos).map_err(|_| Erro::HexImpar)?;
        Ok(Self(bytes.into()))
    }

    pub fn bytes(&self) -> &Bytes {
        &self.0
    }
}

impl TryFrom<Bytes> for Dados {
    type Error = Erro;

    fn try_from(bytes: Bytes) -> Result<Self, Erro> {
        conferir_tamanho(bytes.len())?;
        Ok(Self(bytes))
    }
}

/// Mostra só o tamanho: a entrada pode conter uma assinatura e não deve parar em log.
impl fmt::Debug for Dados {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Dados({} bytes)", self.0.len())
    }
}

pub(crate) fn conferir_tamanho(bytes: usize) -> Result<(), Erro> {
    if bytes > LIMITE_BYTES {
        return Err(Erro::EntradaGrande {
            bytes,
            limite: LIMITE_BYTES,
        });
    }
    Ok(())
}

/// O que a pessoa vai assinar. Sem `rede`, a assinatura vale em qualquer rede.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entrada {
    Chamada {
        rede: Option<U256>,
        chamada: Chamada,
    },
    Criacao {
        rede: Option<U256>,
        valor: U256,
        codigo: Dados,
    },
    Mensagem {
        rede: Option<U256>,
        contrato: Option<Address>,
        hash: B256,
    },
}

/// Chamada a um endereço, externa ou aninhada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chamada {
    pub destino: Address,
    /// Em wei.
    pub valor: U256,
    pub dados: Dados,
}
