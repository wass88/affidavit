//! Affidavit の end-to-end テスト。
//!
//! - Notary の 6 契約がすべて成り立ち、各例が実機 VM で期待どおりに動く
//! - 偽証(perjury.lang.af)・公理・再定義・機械を参照する spec はすべて拒否される
//! - カーネルで直接評価した spec と、コンパイル結果の実機実行が一致する

use affidavit::contract::check_contract;
use affidavit::kernel::env::Env;
use affidavit::kernel::nterm::{napp, nconst, NTerm};
use affidavit::kernel::reduce::normalize;
use affidavit::kernel::term::{show, spine, Term};
use affidavit::meta::loader::load_language;
use affidavit::reflect::{nat_to_u64, reflect_rprog};
use affidavit::reg::{Halt, Vm};
use std::collections::HashSet;

const SPEC: &str = include_str!("../lang/notary/spec.af");
const IMPL: &str = include_str!("../lang/notary/impl.af");
const PROOF: &str = include_str!("../lang/notary/proof.af");

/// 仕様 → 機械 → 残りのファイル の順にロードする。
fn env_with(spec: &str, rest: &[&str]) -> (Env, HashSet<String>) {
    let rest: Vec<(&str, &str)> = rest.iter().map(|s| ("file", *s)).collect();
    let l = load_language(("spec", spec), &rest).expect("files must load");
    (l.env, l.spec_names)
}

fn load_err(spec: &str, rest: &[&str]) -> String {
    let rest: Vec<(&str, &str)> = rest.iter().map(|s| ("file", *s)).collect();
    match load_language(("spec", spec), &rest) {
        Ok(_) => panic!("must be rejected"),
        Err(e) => e,
    }
}

/// (compiler main) を実機 VM で走らせ、出力バイトを返す。
fn run(prog: &str, input: &[u8]) -> String {
    let (env, spec_names) = env_with(SPEC, &[IMPL, PROOF, prog]);
    let items = check_contract(&env, &spec_names);
    for it in &items {
        assert!(it.ok, "contract `{}` failed: {}", it.name, it.why);
    }
    let rp = normalize(&env, &napp(nconst("compiler"), nconst("main")).lower());
    let code = reflect_rprog(&env, &rp).expect("RProg");
    let mut vm = Vm::new(input.iter().map(|&b| b as i64).collect());
    assert_eq!(vm.run(&code, 100_000_000), Halt::Hlt);
    String::from_utf8(vm.output.iter().map(|&w| w as u8).collect()).unwrap()
}

#[test]
fn notary_satisfies_all_six_contracts() {
    let (env, spec_names) = env_with(SPEC, &[IMPL, PROOF, include_str!("../examples/hello.prog.af")]);
    for it in check_contract(&env, &spec_names) {
        assert!(it.ok, "`{}`: {}", it.name, it.why);
    }
}

#[test]
fn hello() {
    assert_eq!(run(include_str!("../examples/hello.prog.af"), b""), "Hello, world!\n");
}

#[test]
fn fizzbuzz() {
    let want: String = (1..=100)
        .map(|i| match (i % 3, i % 5) {
            (0, 0) => "FizzBuzz\n".to_string(),
            (0, _) => "Fizz\n".to_string(),
            (_, 0) => "Buzz\n".to_string(),
            _ => format!("{}\n", i),
        })
        .collect();
    assert_eq!(run(include_str!("../examples/fizzbuzz.prog.af"), b""), want);
}

#[test]
fn digitsum() {
    let p = include_str!("../examples/digitsum.prog.af");
    for (i, o) in [("27", "9\n"), ("99", "18\n"), ("00", "0\n"), ("19", "10\n")] {
        assert_eq!(run(p, i.as_bytes()), o, "input {i}");
    }
}

#[test]
fn reverse_and_cat() {
    assert_eq!(run(include_str!("../examples/reverse.prog.af"), b"stressed"), "desserts");
    assert_eq!(run(include_str!("../examples/cat.prog.af"), b"notarized\n"), "notarized\n");
}

#[test]
fn primes() {
    let want: String = (2..=100u32)
        .filter(|n| (2..*n).all(|d| n % d != 0))
        .map(|n| format!("{}\n", n))
        .collect();
    assert_eq!(run(include_str!("../examples/primes.prog.af"), b""), want);
}

#[test]
fn brainfuck_interpreter() {
    let bf = b"++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.!";
    assert_eq!(run(include_str!("../examples/bf.prog.af"), bf), "Hello World!\n");
    assert_eq!(run(include_str!("../examples/bf.prog.af"), b",[.,]!echo"), "echo");
}

/// ★ 偽証: 仕様は正しいまま、実装のコンパイラだけが引き算を足し算へ翻訳する。宣誓は同じでも、カーネルが拒否する。
#[test]
fn perjury_is_rejected() {
    let err = load_err(SPEC, &[include_str!("../examples/perjury.impl.af"), PROOF]);
    assert!(err.contains("exec_op"), "{err}");
}

/// ★ 抜け道 1: 証明の代わりに公理を置く。
#[test]
fn axioms_are_rejected() {
    let err = load_err(SPEC, &["(axiom lie (Eq Nat O (S O)))"]);
    assert!(err.contains("axiom `lie`"), "{err}");
    let err = load_err("(axiom lie (Eq Nat O (S O)))", &[]);
    assert!(err.contains("axiom `lie`"), "{err}");
}

/// ★ 抜け道 2: 正準命題や機械を定義し直す。
#[test]
fn redefinitions_are_rejected() {
    // 実装ファイルで機械・命題・仕様を定義し直す
    for src in ["(def Sat Nat O)", "(def run Nat O)", "(inductive RI 0 (RNop))", "(inductive Fresh 0 (RHlt))", "(def spec Nat O)"] {
        let err = load_err(SPEC, &[src]);
        assert!(err.contains("already defined"), "{src}: {err}");
    }
    // 仕様ファイルで機械の名前を先取りする(機械の読み込みが失敗する)
    let err = load_err("(def run Nat O)", &[]);
    assert!(err.contains("already defined") && err.contains("machine"), "{err}");
}

/// ★ 抜け道 3: 言語の意味を「コンパイル結果を RISC で走らせたもの」と定義する。
///   仕様ファイルは機械より前に読み込まれるので、機械の名前はまだ存在せず、読み込みが失敗する。
#[test]
fn spec_cannot_mention_the_machine() {
    let spec = "
      (inductive Cheat 0 (cheat))
      (def spec (-> Nat (-> Cheat (-> List Obs)))
        (lambda ((n Nat) (p Cheat) (inp List)) (robs (run n (rcons RHlt rnil) (rinit_in inp)))))";
    let err = load_err(spec, &[]);
    assert!(err.contains("robs") || err.contains("run") || err.contains("RHlt"), "{err}");
}

/// ★ 抜け道 4: spec を仕様ファイルではなく実装ファイルに書く。契約違反。
#[test]
fn spec_outside_the_specification_is_rejected() {
    let impl_src = "
      (def compiler (-> Pg RProg) (lambda (p Pg) (rcons RHlt rnil)))";
    let spec_file = SPEC.replace("(def spec ", "(def spec_orig ");
    let (env, spec_names) = env_with(&spec_file, &[impl_src,
        "(def spec (-> Nat (-> Pg (-> List Obs))) (lambda ((n Nat) (p Pg) (inp List)) (robs (run n (compiler p) (rinit_in inp)))))"]);
    let items = check_contract(&env, &spec_names);
    let spec = items.iter().find(|i| i.name == "spec").unwrap();
    assert!(!spec.ok && spec.why.contains("specification file"), "{}", spec.why);
}

fn nat(n: u64) -> NTerm {
    (0..n).fold(nconst("O"), |t, _| napp(nconst("S"), t))
}
fn list(xs: &[u64]) -> NTerm {
    xs.iter().rev().fold(nconst("nil"), |t, &x| napp(napp(nconst("cons"), nat(x)), t))
}
fn list_value(env: &Env, t: &Term) -> Vec<u64> {
    let mut out = Vec::new();
    let mut t = normalize(env, t);
    loop {
        let (h, args) = spine(&t);
        match h {
            Term::Const(c) if c == "nil" => return out,
            Term::Const(c) if c == "cons" => {
                out.push(nat_to_u64(env, &args[0]).expect("Nat"));
                t = args[1].clone();
            }
            _ => panic!("not a list: {}", show(&t)),
        }
    }
}

/// ★ カーネルで直接評価した意味(spec)と、実機 VM の実行が一致する。
#[test]
fn spec_agrees_with_the_machine() {
    let (env, _) = env_with(SPEC, &[IMPL, PROOF, include_str!("../examples/digitsum.prog.af")]);
    // spec 8 main "27" = obs [10, 57] true(出力テープは新しい順)
    let spec = napp(napp(napp(nconst("spec"), nat(8)), nconst("main")), list(&[50, 55]));
    let out = list_value(&env, &napp(nconst("oOut"), spec.clone()).lower());
    assert_eq!(out, vec![10, 57]);
    // steps 8 main "27" ≥ 8(進行)
    let steps = napp(napp(napp(nconst("steps"), nat(8)), nconst("main")), list(&[50, 55]));
    assert!(nat_to_u64(&env, &steps.lower()).unwrap() >= 8);
}
