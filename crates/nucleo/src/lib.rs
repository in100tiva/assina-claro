//! Núcleo do Assina Claro.
//!
//! Biblioteca pura, compilada sem `std`, para garantir ausência de acesso
//! à rede, ao disco e à tela.

#![no_std]

extern crate alloc;

mod abi;
mod descritor;
mod entrada;
mod erro;
mod exibicao;
mod formato;
mod leitura;
mod mensagem;
mod transacao;

pub use abi::{ChamadaLida, decodificar};
pub use descritor::{
    Contexto, ContextoDeMensagem, Contrato, Descritor, Dominio, Fabrica, Implantacao,
    LIMITE_DESCRITOR, Mapa, Metadados, Token, Valor, ler_descritor,
};
pub use entrada::{Chamada, Dados, Entrada, LIMITE_BYTES};
pub use erro::Erro;
pub use exibicao::{
    CampoDescrito, Cifra, Formato, Item, Iteracao, Origem, Proposito, Visibilidade,
};
pub use formato::{Codificacao, Exibicao, Fonte, NomeDeEndereco, Teto, TipoDeEndereco};
pub use leitura::{Ativo, Campo, Confianca, Intencao, Risco, Texto};
pub use mensagem::{Alerta, MensagemLida, ler_mensagem};
pub use transacao::{Acesso, Delegacao, Envelope, Transacao, ler_transacao};
