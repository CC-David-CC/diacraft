//! The generator writes the same files on every machine. Each system's maths library rounds the last digit of a sine or a `hypot` its own way, so a number that holds one
//! with all its digits makes another file, with another SHA-256 than the committed stencil index names, and a program refuses it. Here the generator runs with another maths library put in
//! front of the system's, and must still write the committed index.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The other library. `OTHER_MATHS=hypot` gives a `hypot` made with a fused multiply-add, whose last digit is at times another: it changed the one file that the ARM runner of the release
/// changed too. `OTHER_MATHS=every` moves each result up, down or not at all by one unit in the last place, by its arguments; a result of few bits is exact in
/// every library and stays. The functions that were called are written to `OTHER_MATHS_CALLS`, one to a line.
const LIBRARY: &str = r#"
#define _GNU_SOURCE
#include <dlfcn.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int every(void) { static int e = -1; if (e < 0) { const char *m = getenv("OTHER_MATHS"); e = m && !strcmp(m, "every"); } return e; }
static uint64_t bits(double x) { uint64_t u; memcpy(&u, &x, 8); return u; }
static double other(double r, double x, double y) {
    uint64_t u = bits(r), e = (u >> 52) & 0x7ff;
    if (!every() || e == 0 || e == 0x7ff || (u & 0xfffff) == 0) return r;
    uint64_t h = (bits(x) * 0x9E3779B97F4A7C15u) ^ (bits(y) * 0xC2B2AE3D27D4EB4Fu);
    u += (h ^ (h >> 31)) % 3;
    u -= 1;
    memcpy(&r, &u, 8);
    return r;
}
#define ONE(f) static long n_##f; double f(double x) { static double (*g)(double); if (!g) g = dlsym(RTLD_NEXT, #f); n_##f++; return other(g(x), x, 0); }
#define TWO(f) static long n_##f; double f(double x, double y) { static double (*g)(double, double); if (!g) g = dlsym(RTLD_NEXT, #f); n_##f++; return other(g(x, y), x, y); }
ONE(sin) ONE(cos) ONE(tan) ONE(asin) ONE(acos) ONE(atan) ONE(sinh) ONE(cosh) ONE(tanh) ONE(exp) ONE(exp2) ONE(expm1) ONE(log) ONE(log2) ONE(log10) ONE(log1p) ONE(cbrt)
TWO(atan2) TWO(pow)
void sincos(double x, double *s, double *c) { *s = sin(x); *c = cos(x); }
static long n_hypot;
double hypot(double x, double y) {
    double a = fabs(x), b = fabs(y), t;
    n_hypot++;
    if (a < b) { t = a; a = b; b = t; }
    if (b == 0) return a;
    t = b + b;
    return other(t >= a ? sqrt(fma(t, a, (a - b) * (a - b))) : sqrt(fma(a, a, b * b)), x, y);
}
__attribute__((destructor)) static void said(void) {
    const char *path = getenv("OTHER_MATHS_CALLS");
    FILE *o = path ? fopen(path, "w") : 0;
    if (!o) return;
#define SAY(f) if (n_##f) fprintf(o, "%s\n", #f);
    SAY(sin) SAY(cos) SAY(tan) SAY(asin) SAY(acos) SAY(atan) SAY(sinh) SAY(cosh) SAY(tanh) SAY(exp) SAY(exp2) SAY(expm1) SAY(log) SAY(log2) SAY(log10) SAY(log1p) SAY(cbrt)
    SAY(atan2) SAY(pow) SAY(hypot)
    fclose(o);
}
"#;

fn index_files(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).filter(|name| name.ends_with(".tsv")).collect()
}

/// Runs the generator with the library in the mode `mode`: the stencils whose index is not the committed one, and the functions of the maths library that were called.
fn with_other_maths(mode: &str) -> (Vec<String>, Vec<String>) {
    let dir = std::env::temp_dir().join(format!("diacraft-stencil-gen-{}-other-maths-{mode}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (source, library, calls, out) = (dir.join("other.c"), dir.join("other.so"), dir.join("calls.txt"), dir.join("out"));
    std::fs::write(&source, LIBRARY).unwrap();
    // The compiler every Linux build of Rust links with.
    let built = Command::new("cc")
        .args(["-O1", "-fno-builtin", "-ffp-contract=off", "-shared", "-fPIC", "-o"])
        .arg(&library)
        .arg(&source)
        .args(["-lm", "-ldl"])
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let run = Command::new(env!("CARGO_BIN_EXE_diacraft-stencil-gen"))
        .arg("--out")
        .arg(&out)
        .env("LD_PRELOAD", &library)
        .env("OTHER_MATHS", mode)
        .env("OTHER_MATHS_CALLS", &calls)
        .env_remove("CRAFT_FONTS_DIR")
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let called = std::fs::read_to_string(&calls).expect("the other library was in front of the system's").lines().map(str::to_owned).collect();
    let (made, held) = (out.join("index"), PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/engine/stencil-index"));
    let names = index_files(&made);
    assert_eq!(names, index_files(&held));
    assert!(names.len() > 250, "{}", names.len());
    let differ = names.into_iter().filter(|name| std::fs::read(made.join(name)).unwrap() != std::fs::read(held.join(name)).unwrap()).collect();
    std::fs::remove_dir_all(&dir).unwrap();
    (differ, called)
}

/// What to do about it, in the message of a failure.
const FIX: &str = "a stencil's numbers come from the functions of `stencil::maths` (engine) and `maths` (calc), never from `f64::sin` and its kin";

#[test]
fn the_files_are_the_same_where_hypot_is_made_with_a_fused_multiply_add() {
    let (differ, _) = with_other_maths("hypot");
    assert!(differ.is_empty(), "{} files of the index differ: {differ:?}: {FIX}", differ.len());
}

#[test]
fn the_files_are_the_same_whatever_the_last_digit_of_the_systems_maths_library_and_it_is_not_asked() {
    let (differ, called) = with_other_maths("every");
    assert!(differ.is_empty(), "{} files of the index differ: {differ:?}; the generator asked the system for {called:?}: {FIX}", differ.len());
    assert!(called.is_empty(), "the generator asked the system's maths library for {called:?}: {FIX}");
}
