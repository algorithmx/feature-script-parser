//! The fuzz gate: the parser must survive hostile input.
//!
//! The inputs are generated, not recorded: a seeded generator (the same
//! input on every run, so a failure can be reproduced) produces token soup,
//! random bytes, truncated programs and mutated fixtures. Every input is
//! parsed, printed and (when it parsed cleanly) parsed again; the parser must
//! not panic, must not take unbounded time, and must keep its caps.
//!
//! The number of inputs is `FS_FUZZ_INPUTS` (2,000 by default, enough for the
//! CI; a long run sets it higher).

#![cfg(test)]

use fs_syntax::{parse_module, parse_module_recovering, print_module};
use std::time::{Duration, Instant};

/// How many inputs the gate runs. The CI uses the default; a long run raises
/// it.
fn input_count() -> usize {
    std::env::var("FS_FUZZ_INPUTS").ok().and_then(|v| v.parse().ok()).unwrap_or(2_000)
}

/// A small seeded generator (xorshift64): the same sequence on every run, so
/// a failure is reproducible.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        let m = u64::try_from(n).unwrap_or(u64::MAX);
        usize::try_from(self.next().checked_rem(m).unwrap_or(0)).unwrap_or(0)
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// The vocabulary the token soup is built from.
#[rustfmt::skip]
const TOKENS: &[&str] = &[
    "FeatureScript", "3132;", "import", "(", "path", ":", "\"onshape/std/geometry.fs\"", ",", "version", "\"1.0\"", ")", ";", "export",
    "function", "const", "enum", "type", "predicate", "operator", "annotation", "{", "}", "var", "is", "number", "string", "map", "array",
    "return", "if", "else", "for", "in", "while", "break", "continue", "try", "catch", "throw", "new", "box", "as", "precondition",
    "defineFeature", "definition", "context", "id", "=", "+", "-", "*", "/", "%", "^", "<", ">", "==", "!=", "&&", "||", "!", "?", ":",
    "->", "::", ".", ",", "[", "]", "x", "y", "z", "foo", "Bar", "1", "2.5", "\"text\"", "// comment", "/*", "*/", "\\u0041", "\\q", "✨",
    "é", "\u{feff}", "'", "@name", "++", "--", "case", "switch", "assert",
];

/// A program of random tokens.
fn token_soup(rng: &mut Rng) -> String {
    let n = rng.below(200).saturating_add(1);
    let mut s = String::new();
    for _ in 0..n {
        s.push_str(rng.pick(TOKENS));
        s.push(' ');
    }
    s
}

/// Random bytes, as valid UTF-8 (the parser works on text).
fn random_bytes(rng: &mut Rng) -> String {
    let n = rng.below(400);
    let mut s = String::new();
    for _ in 0..n {
        // A mixture of ASCII, control characters and two-byte characters.
        let byte = match rng.below(4) {
            0 => b'a'.saturating_add(u8::try_from(rng.below(26)).unwrap_or(0)),
            1 => 0x20u8.saturating_add(u8::try_from(rng.below(0x5f)).unwrap_or(0)),
            2 => 0x80u8.saturating_add(u8::try_from(rng.below(0x40)).unwrap_or(0)),
            _ => 0xef,
        };
        s.push(char::from(byte));
    }
    s
}

/// A prefix of a program: the input is cut at an arbitrary point.
fn truncated(rng: &mut Rng, base: &str) -> String {
    if base.is_empty() {
        return String::new();
    }
    let n = rng.below(base.len());
    // A cut in the middle of a character is replaced, so the text stays UTF-8.
    let mut s = base[..n].to_string();
    if !s.is_char_boundary(n) && !s.is_empty() {
        s.pop();
    }
    s
}

/// The fixtures of the repository, as a base for the mutations.
fn fixtures() -> Vec<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "fs") {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    out.push(text);
                }
            }
        }
    }
    out
}

/// A fixture with a few characters changed.
fn mutated(rng: &mut Rng, base: &str) -> String {
    let mut bytes: Vec<char> = base.chars().collect();
    if bytes.is_empty() {
        return String::new();
    }
    let changes = rng.below(8).saturating_add(1);
    for _ in 0..changes {
        let at = rng.below(bytes.len());
        bytes[at] = rng.pick(TOKENS).chars().next().unwrap_or('x');
    }
    bytes.into_iter().collect()
}

/// The diagnostics of a parse never exceed the cap.
const DIAGNOSTIC_CAP: usize = 1_000;

#[test]
fn the_parser_survives_hostile_input() {
    let count = input_count();
    let bases = fixtures();
    let mut rng = Rng(0x5eed_1234_9abc_def0);
    let mut failures: Vec<String> = Vec::new();
    let start = Instant::now();

    for i in 0..count {
        let src = match i % 4 {
            0 => token_soup(&mut rng),
            1 => random_bytes(&mut rng),
            2 => {
                let base = if bases.is_empty() { String::from("FeatureScript 3132;\n") } else { bases[rng.below(bases.len())].clone() };
                truncated(&mut rng, &base)
            }
            _ => {
                let base = if bases.is_empty() { String::from("FeatureScript 3132;\n") } else { bases[rng.below(bases.len())].clone() };
                mutated(&mut rng, &base)
            }
        };

        let one = Instant::now();
        let out = parse_module_recovering(&src);
        let elapsed = one.elapsed();
        if elapsed > Duration::from_secs(10) {
            failures.push(format!("input {i}: the parse took {elapsed:?}"));
            continue;
        }
        if out.diagnostics.len() > DIAGNOSTIC_CAP {
            failures.push(format!("input {i}: {} diagnostics", out.diagnostics.len()));
            continue;
        }
        // A clean parse round-trips: the printed text parses again, and the
        // printer is canonical, so the two printings are equal.
        if let Ok(module) = parse_module(&src) {
            let printed = print_module(&module);
            match parse_module(&printed) {
                Ok(reparsed) => {
                    let reprinted = print_module(&reparsed);
                    if printed != reprinted {
                        failures.push(format!("input {i}: the round-trip differs"));
                    }
                }
                Err(e) => failures.push(format!("input {i}: the printed text does not parse again: {e}")),
            }
        }
        if failures.len() > 10 {
            break;
        }
    }
    assert!(failures.is_empty(), "{} of {count} inputs failed:\n{}", failures.len(), failures.join("\n"));
    eprintln!("{count} hostile inputs parsed in {:?}", start.elapsed());
}
