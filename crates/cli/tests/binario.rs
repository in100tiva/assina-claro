use std::process::Command;

#[test]
fn sai_com_codigo_2_e_informa_nao_implementado() {
    let saida = Command::new(env!("CARGO_BIN_EXE_assina-claro"))
        .output()
        .expect("falha ao executar assina-claro");

    assert_eq!(saida.status.code(), Some(2));
    assert!(saida.stdout.is_empty());
    assert_eq!(
        std::str::from_utf8(&saida.stderr),
        Ok("assina-claro: a leitura de transações ainda não foi implementada\n")
    );
}
