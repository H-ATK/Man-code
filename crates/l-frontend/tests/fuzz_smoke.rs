//! Deterministic fuzz smoke: random source text must never make lex/parse panic.
//!
//! This is not coverage-guided fuzzing; it is a cheap regression gate for the
//! "parser panics on weird input" class. Every case is reproducible from the
//! fixed seed printed in the assertion message.

use l_frontend::{lex, parse};

fn next(seed: &mut u64) -> u64 {
    // xorshift64*: deterministic, no external dependency.
    let mut x = *seed;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *seed = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn random_source(seed: &mut u64, max_len: usize) -> String {
    // Include syntax soup plus multi-byte characters; lexer/parser must
    // diagnose instead of slicing on a non-char-boundary.
    let charset: Vec<char> = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789{}()[];,+-*/%<>=!&|^~.:#@\"' \n\t_中文🙂"
        .chars()
        .collect();
    let len = (next(seed) as usize) % (max_len + 1);
    let mut out = String::with_capacity(len);
    for _ in 0..len {
        out.push(charset[(next(seed) as usize) % charset.len()]);
    }
    out
}

fn cases(default: usize) -> usize {
    std::env::var("MAN_FUZZ_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|n| *n > 0)
        .unwrap_or(default)
}

#[test]
fn random_sources_do_not_panic_in_lex_or_parse() {
    let mut seed = 0x1234_5678_9abc_def0u64;
    for case in 0..cases(3000) {
        let src = random_source(&mut seed, 240);
        let src_for_msg = src.clone();
        let result = std::panic::catch_unwind(|| {
            let _ = lex(&src);
            let _ = parse(&src);
            let _ = l_frontend::parser::parse_expr_only(&src);
        });
        assert!(
            result.is_ok(),
            "lex/parse panicked at case {case}, seed=0x123456789abcdef0, source={src_for_msg:?}"
        );
    }
}
