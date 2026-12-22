#![no_main]

libfuzzer_sys::fuzz_target!(|entrada: &[u8]| fuzz::transacao(entrada));
