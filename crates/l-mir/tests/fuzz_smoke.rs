//! Deterministic fuzz smoke: random sources must not make lower/verify panic.

use l_frontend::parse;
use l_hir::{check, resolve, NoLibraries};
use l_mir::{lower, verify};
use l_types::Target;

fn next(seed: &mut u64) -> u64 {
    let mut x = *seed;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *seed = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn random_source(seed: &mut u64, max_len: usize) -> String {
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
fn random_sources_do_not_panic_in_lower_or_verify() {
    let mut seed = 0xfeed_face_1234_5678u64;
    for case in 0..cases(600) {
        let src = random_source(&mut seed, 220);
        let src_for_msg = src.clone();
        let result = std::panic::catch_unwind(|| {
            let parsed = parse(&src);
            let mut resolved = resolve(&parsed.program, Target::X86_64, &NoLibraries);
            if !resolved.diags.is_empty() {
                return;
            }
            let checked = check(&mut resolved.hir, &mut resolved.types);
            if !checked.is_empty() {
                return;
            }
            let lowered = lower(&resolved.hir, &mut resolved.types);
            if lowered.diags.is_empty() {
                let _ = verify(&lowered.mir, &resolved.types);
            }
        });
        assert!(
            result.is_ok(),
            "lower/verify panicked at case {case}, seed=0xfeedface12345678, source={src_for_msg:?}"
        );
    }
}
