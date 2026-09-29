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
use affidavit::meta::loader::load_framework;
use affidavit::reflect::{nat_to_u64, reflect_rprog};
use affidavit::reg::{Halt, Vm};
use affidavit::sexp::load_user_str;
use std::collections::HashSet;

const NOTARY: &str = include_str!("../lang/notary.lang.af");

fn env_with(files: &[&str]) -> (Env, HashSet<String>) {
    let fw = load_framework().expect("framework");
    let mut env = fw.env;
    for f in files {
        load_user_str(&mut env, f).expect("user file must load");
    }
    (env, fw.machine_names)
}

/// (compiler main) を実機 VM で走らせ、出力バイトを返す。
fn run(prog: &str, input: &[u8]) -> String {
    let (env, machine) = env_with(&[NOTARY, prog]);
    let items = check_contract(&env, &machine);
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
    let (env, machine) = env_with(&[NOTARY, include_str!("../examples/hello.prog.af")]);
    for it in check_contract(&env, &machine) {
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

/// ★ 偽証: コンパイラが引き算を足し算へ翻訳する。宣誓は同じでも、カーネルが拒否する。
#[test]
fn perjury_is_rejected() {
    let mut env = load_framework().unwrap().env;
    let err = load_user_str(&mut env, include_str!("../examples/perjury.lang.af"))
        .expect_err("perjury must be rejected");
    assert!(err.contains("exec_op"), "{err}");
}

/// ★ 抜け道 1: 証明の代わりに公理を置く。
#[test]
fn axioms_are_rejected() {
    let mut env = load_framework().unwrap().env;
    let err = load_user_str(&mut env, "(axiom lie (Eq Nat O (S O)))").expect_err("axiom");
    assert!(err.contains("axiom `lie`"), "{err}");
}

/// ★ 抜け道 2: 正準命題や機械を定義し直す。
#[test]
fn redefinitions_are_rejected() {
    for src in ["(def Sat Nat O)", "(def run Nat O)", "(inductive RI 0 (RNop))", "(inductive Fresh 0 (RHlt))"] {
        let mut env = load_framework().unwrap().env;
        let err = load_user_str(&mut env, src).expect_err(src);
        assert!(err.contains("already defined"), "{src}: {err}");
    }
}

/// ★ 抜け道 3: 言語の意味を「コンパイル結果を RISC で走らせたもの」と定義する。
///   spec の δ 閉包が機械層に触れるので契約違反。
#[test]
fn spec_that_mentions_the_machine_is_rejected() {
    let src = "
      (inductive Cheat 0 (cheat))
      (def compiler (-> Cheat RProg) (lambda (p Cheat) (rcons RHlt rnil)))
      (def spec (-> Nat (-> Cheat (-> List Obs)))
        (lambda ((n Nat) (p Cheat) (inp List)) (robs (run n (compiler p) (rinit_in inp)))))";
    let (env, machine) = env_with(&[src]);
    let items = check_contract(&env, &machine);
    let spec = items.iter().find(|i| i.name == "spec").unwrap();
    assert!(!spec.ok);
    assert!(spec.why.contains("depends on the machine"), "{}", spec.why);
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
    let (env, _) = env_with(&[NOTARY, include_str!("../examples/digitsum.prog.af")]);
    // spec 8 main "27" = obs [10, 57] true(出力テープは新しい順)
    let spec = napp(napp(napp(nconst("spec"), nat(8)), nconst("main")), list(&[50, 55]));
    let out = list_value(&env, &napp(nconst("oOut"), spec.clone()).lower());
    assert_eq!(out, vec![10, 57]);
    // steps 8 main "27" ≥ 8(進行)
    let steps = napp(napp(napp(nconst("steps"), nat(8)), nconst("main")), list(&[50, 55]));
    assert!(nat_to_u64(&env, &steps.lower()).unwrap() >= 8);
}
