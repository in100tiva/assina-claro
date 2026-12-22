/// Motivo da recusa. Guarda tamanho, posição e no máximo um caractere da entrada.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Erro {
    #[error("entrada vazia")]
    EntradaVazia,
    #[error("entrada com {bytes} bytes passa do limite de {limite}")]
    EntradaGrande { bytes: usize, limite: usize },
    #[error("caractere {caractere:?} na posição {posicao} não é hexadecimal")]
    HexInvalido { caractere: char, posicao: usize },
    #[error("hexadecimal com número ímpar de dígitos")]
    HexImpar,
    #[error("texto de exibição vazio")]
    TextoVazio,
}
