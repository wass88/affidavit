//! BF(Brainfuck)をメタ言語(CIC 断片 + 再帰子)で実装できることの実証。
//!
//! `lang/bf.lang` は BF の構文 `Cmd`(コマンドストリーム)と fuel 駆動インタプリタ
//! `run` をカーネル内に定義する。小さな BF プログラムをカーネルの正規化器で反射的に
//! 実行し、出力を `refl` で確定する(= `bf_certN` が型検査を通る = カーネル検査済み)。
//! ループ付き prog3 が通ることが「BF を実装できるほど表現力がある」ことの核心。

use compiler_proof::driver::nat_to_u64;
use compiler_proof::kernel::env::Env;
use compiler_proof::kernel::nterm::{napp, nconst, NTerm};
use compiler_proof::kernel::reduce::normalize;
use compiler_proof::meta::loader;
use compiler_proof::sexp;

/// risc 環境(arith/prelude を含む)に bf.lang を載せた環境。
/// この `load_str` が成功する = `bf_certN`(反射実行 = 期待出力)が型検査を通った証拠。
fn bf_env() -> Env {
    let mut env = loader::load_risc().expect("base risc env must load");
    sexp::load_str(&mut env, include_str!("../lang/bf.lang"))
        .expect("bf.lang must load (reflective BF execution must type-check)");
    env
}

/// カーネル内 BF 実装の構文・状態・インタプリタ・反射証明が出揃っている。
#[test]
fn kernel_implements_brainfuck() {
    let env = bf_env();
    // 構文(コマンドストリーム)と再帰子。BF の 8 命令すべて。
    assert!(env.get("Cmd").is_some());
    assert!(env.get("Cmd_rec").is_some());
    assert!(env.get("cLoop").is_some(), "loops are the Turing-complete core");
    assert!(env.get("cIn").is_some(), ", (input) completes the 8-instruction BF");
    // 状態とインタプリタ。
    assert!(env.get("BSt").is_some());
    assert!(env.get("run").is_some());
    assert!(env.get("bf_init").is_some());
    assert!(env.get("bf_start").is_some());
    // 反射実行による出力証明(型検査を通っている)。
    assert!(env.get("bf_cert1").is_some(), "+++.  => [3]");
    assert!(env.get("bf_cert2").is_some(), "+.+.  => [1,2]");
    assert!(
        env.get("bf_cert3").is_some(),
        "++[>+++<-]>.  => [6] (loop executed reflectively)"
    );
    assert!(env.get("bf_cert4").is_some(), ",+.  with input [5] => [6]");
    assert!(env.get("bf_cert5").is_some(), ",.,.  with input [7,9] => [7,9]");
}

/// インタプリタを実際に正規化して出力リストを取り出し、期待値と一致するか独立に確認。
/// (refl 証明とは別経路で、Rust 側から normalize して読み出す。)
#[test]
fn brainfuck_outputs_match_by_normalization() {
    let env = bf_env();
    // (prog, fuel, 入力, 期待出力)
    let cases: &[(&str, u32, &[u64], &[u64])] = &[
        ("prog1", 20, &[], &[3]),
        ("prog2", 20, &[], &[1, 2]),
        ("prog3", 60, &[], &[6]),
        ("prog4", 20, &[5], &[6]),
        ("prog5", 20, &[7, 9], &[7, 9]),
    ];
    for (prog, fuel, input, expected) in cases {
        // 初期状態 (bf_start <input>)
        let state = napp(nconst("bf_start"), num_list(input));
        // bout (run <fuel> <prog> state)
        let run_app = NTerm::App(
            Box::new(NTerm::App(
                Box::new(napp(nconst("run"), num(*fuel))),
                Box::new(nconst(prog)),
            )),
            Box::new(state),
        );
        let term = napp(nconst("bout"), run_app).lower();
        let got = list_to_vec(&env, &normalize(&env, &term));
        assert_eq!(&got, expected, "BF output for {prog}");
    }
}

/// カーネル内パーサ `parse` と `bfeval`(ソース読み込み実行)が揃っている。
#[test]
fn kernel_parses_and_runs_brainfuck_source() {
    let env = bf_env();
    assert!(env.get("parse").is_some(), "token list -> Cmd parser");
    assert!(env.get("bfeval").is_some(), "read source + run");
    assert!(env.get("PRes").is_some());
    // ソースを読み込んで実行した反射証明(型検査済み)。
    assert!(env.get("bf_src_cert3").is_some(), "parse ++[>+++<-]>. => [6]");
    assert!(env.get("bf_src_cert4").is_some(), "parse ,+. (in [5]) => [6]");
    assert!(env.get("bf_src_cert6").is_some(), "parse +++[>++++<-]>. => [12]");
}

/// 実際の BF ソース文字列を Rust 側でトークン化し、カーネルの parse+run で実行して
/// 出力を検証する(= 言語が「BF ソースを読み込んで走らせる」ことの実証)。
#[test]
fn reads_real_brainfuck_source_strings() {
    let env = bf_env();
    // (BF ソース, 入力, 期待出力)
    let cases: &[(&str, &[u64], &[u64])] = &[
        ("+++.", &[], &[3]),
        ("+.+.", &[], &[1, 2]),
        ("++[>+++<-]>.", &[], &[6]),     // 2*3
        ("+++[>++++<-]>.", &[], &[12]),  // 3*4
        (",+.", &[5], &[6]),             // 入力 +1 出力
        (",.,.", &[7, 9], &[7, 9]),      // 入力エコー
        // ネストループ: 外2回×(内で cell1=2 を cell2 へ移送) → cell2 = 4
        ("++[>++[>+<-]<-]>>.", &[], &[4]),
    ];
    for (src, input, expected) in cases {
        let toks = tokenize(src);
        // bfeval 120 120 <toks> <input>
        let app = napp(nconst("bfeval"), num(120));
        let app = napp(app, num(120));
        let app = napp(app, num_list(&toks));
        let app = napp(app, num_list(input));
        let got = list_to_vec(&env, &normalize(&env, &app.lower()));
        assert_eq!(&got, expected, "BF source {src:?}");
    }
}

/// BF ソース文字列をトークン符号列へ(1=+ 2=- 3=< 4=> 5=. 6=, 7=[ 8=])。
fn tokenize(src: &str) -> Vec<u64> {
    src.chars()
        .filter_map(|c| match c {
            '+' => Some(1),
            '-' => Some(2),
            '<' => Some(3),
            '>' => Some(4),
            '.' => Some(5),
            ',' => Some(6),
            '[' => Some(7),
            ']' => Some(8),
            _ => None,
        })
        .collect()
}

/// Nat の slice を List リテラル(cons .. nil)の NTerm へ。
fn num_list(xs: &[u64]) -> NTerm {
    let mut t = nconst("nil");
    for &x in xs.iter().rev() {
        t = NTerm::App(Box::new(napp(nconst("cons"), num(x as u32))), Box::new(t));
    }
    t
}

/// Nat リテラルを S(S..O) の NTerm へ。
fn num(n: u32) -> NTerm {
    let mut t = nconst("O");
    for _ in 0..n {
        t = napp(nconst("S"), t);
    }
    t
}

/// 正規化済み List(cons/nil)を Vec<u64> へ。
fn list_to_vec(env: &Env, t: &compiler_proof::kernel::term::Term) -> Vec<u64> {
    use compiler_proof::kernel::term::{spine, Term};
    let mut out = Vec::new();
    let mut cur = t.clone();
    loop {
        let (head, args) = spine(&cur);
        match &head {
            Term::Const(c) if c == "cons" && args.len() == 2 => {
                out.push(nat_to_u64(env, &args[0]).expect("nat element"));
                cur = args[1].clone();
            }
            Term::Const(c) if c == "nil" => break,
            _ => panic!("not a List value: {}", compiler_proof::kernel::term::show(t)),
        }
    }
    out
}
