use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

type Alvo = (&'static str, fn(&[u8]));

/// Todo caso de `fixtures/fuzz` roda em cada teste: as sementes e as falhas já corrigidas.
#[test]
fn casos_guardados_nao_derrubam_o_nucleo() {
    let alvos: [Alvo; 3] = [
        ("calldata", fuzz::calldata),
        ("transacao", fuzz::transacao),
        ("mensagem", fuzz::mensagem),
    ];
    for (nome, alvo) in alvos {
        let pasta = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../fixtures/fuzz")
            .join(nome);
        let casos: Vec<_> = fs::read_dir(pasta).unwrap().collect();
        assert!(!casos.is_empty(), "{nome} sem casos");
        for caso in casos {
            let caso = caso.unwrap().path();
            println!("{}", caso.display());
            let bytes = fs::read(caso).unwrap();
            let inicio = Instant::now();
            alvo(&bytes);
            assert!(inicio.elapsed() < Duration::from_secs(5), "caso lento");
        }
    }
}
