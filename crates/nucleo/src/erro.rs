use crate::Texto;

/// Motivo da recusa. Guarda tamanho, posição, no máximo um caractere da entrada e, em
/// [`Erro::MensagemInvalida`] e [`Erro::DescritorInvalido`], o caminho do campo com os nomes
/// vindos dela, nunca o valor.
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
    #[error("assinatura de função inválida")]
    AssinaturaInvalida,
    #[error("dados sem os 4 bytes que identificam a função")]
    SemSeletor,
    #[error("os dados chamam outra função, não a da assinatura")]
    SeletorDiferente,
    #[error("faltam bytes para os argumentos da função")]
    DadosTruncados,
    #[error("os argumentos não seguem os tipos da função")]
    ArgumentosInvalidos,
    #[error("argumentos aninhados ou numerosos demais para ler")]
    ArgumentosDemais,
    #[error("{bytes} bytes sobram no fim, sem explicação")]
    SobraNoFim { bytes: usize },
    #[error("argumentos codificados de forma fora do padrão")]
    NaoCanonico,
    #[error("isto não é uma transação")]
    NaoETransacao,
    #[error("transação do tipo {0} ainda não é suportada")]
    TipoNaoSuportado(u8),
    #[error("tipo de transação {0} desconhecido")]
    TipoDesconhecido(u8),
    #[error("faltam bytes no fim da transação")]
    TransacaoTruncada,
    #[error("os campos não seguem o formato desse tipo de transação")]
    TransacaoInvalida,
    #[error("transação de delegação sem nenhuma autorização")]
    SemDelegacao,
    #[error("JSON inválido na linha {linha}, coluna {coluna}")]
    JsonInvalido { linha: usize, coluna: usize },
    #[error("mensagem recusada em {campo}: {motivo}")]
    MensagemInvalida { campo: Texto, motivo: &'static str },
    #[error("descritor recusado em {campo}: {motivo}")]
    DescritorInvalido { campo: Texto, motivo: &'static str },
}
