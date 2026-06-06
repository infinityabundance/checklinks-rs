#![no_main]
//! The checker must never panic on arbitrary Zone/Link source bytes. Input is
//! split on a NUL byte into two source files (a, backward).
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data);
    let mut it = s.splitn(2, '\u{0}');
    let a = it.next().unwrap_or("");
    let b = it.next().unwrap_or("");
    checklinks_rs::__fuzz_check(a, b);
});
