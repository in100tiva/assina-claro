use alloc::string::String;
use core::fmt;

use alloy_primitives::{Address, U256};

use crate::{Dados, Erro};

/// O que a operação faz, só com dado bruto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intencao {
    Transferir {
        ativo: Ativo,
        quantidade: U256,
        para: Address,
    },
    Autorizar {
        token: Address,
        gastador: Address,
        quantidade: U256,
    },
    AutorizarColecao {
        colecao: Address,
        operador: Address,
        permitido: bool,
    },
    Desconhecida,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ativo {
    Nativo,
    Token(Address),
}

/// Do menor para o maior. Não existe nível "seguro": falta de alerta não é garantia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risco {
    SemAlerta,
    Atencao,
    Perigo,
}

/// De onde veio a leitura, da origem mais fraca para a mais forte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confianca {
    Desconhecida,
    SeletorProvavel,
    AbiConhecida,
    DescritorOficial,
}

/// Um dado da operação. Sem `exibido`, o campo não tem explicação e isso precisa aparecer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Campo {
    pub rotulo: Texto,
    pub bruto: Dados,
    pub exibido: Option<Texto>,
}

/// Texto para a tela: nunca vazio, com caracteres de controle e invisíveis escapados.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(try_from = "String")]
pub struct Texto(String);

impl Texto {
    pub fn novo(bruto: &str) -> Result<Self, Erro> {
        if bruto.trim().is_empty() {
            return Err(Erro::TextoVazio);
        }
        let mut texto = String::with_capacity(bruto.len());
        for c in bruto.chars() {
            match c {
                '"' | '\'' => texto.push(c),
                // Letras e símbolos para o Unicode, mas em branco na tela.
                '\u{2800}' | '\u{13441}' | '\u{13442}' | '\u{1D159}' => {
                    texto.extend(c.escape_unicode());
                }
                _ => texto.extend(c.escape_debug()),
            }
        }
        Ok(Self(texto))
    }
}

impl TryFrom<String> for Texto {
    type Error = Erro;

    fn try_from(bruto: String) -> Result<Self, Erro> {
        Self::novo(&bruto)
    }
}

impl fmt::Debug for Texto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Texto({} bytes)", self.0.len())
    }
}

impl fmt::Display for Texto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
