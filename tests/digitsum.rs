//! 「\d\d を読み取って和を出力する」問題を、esolang の流儀で1ファイル完結。
//!
//! このプロジェクトは全体が esolang: プログラムをいきなり走らせることはできない。
//! 問題ごとに最適な言語を定義し、(1) 陽な仕様(意味)、(2) コンパイラ、(3) コンパイラが
//! 仕様に沿う証明 を与えて、はじめて実行が許される。`lang/digitsum.lang` はその全工程を
//! 「\d\d の和」について1本に収めている。`load_str` の成功 = 言語定義・コンパイラ・
//! **∀ 適合証明 compile_correct/run_correct/digitSum_spec** がカーネル(CIC 断片)で
//! 型検査を通った = 検証済みであることの証拠。

use compiler_proof::driver::nat_to_u64;
use compiler_proof::kernel::env::Env;
use compiler_proof::kernel::nterm::{napp, nconst, NTerm};
use compiler_proof::kernel::reduce::normalize;
use compiler_proof::meta::prelude::base_env;
use compiler_proof::sexp;

/// 標準環境(prelude のみ)に digitsum.lang を載せた環境。依存はこれだけ = 自己完結。
fn ds_env() -> Env {
    let mut env = base_env();
    sexp::load_str(&mut env, include_str!("../lang/digitsum.lang"))
        .expect("digitsum.lang must load (language + compiler + ∀ proof must type-check)");
    env
}

/// 言語・仕様・コンパイラ・∀ 適合証明・問題への適合が全部そろっている。
#[test]
fn pipeline_is_complete_and_verified() {
    let env = ds_env();
    // ① 言語
    assert!(env.get("Pat").is_some(), "問題に最適化した言語");
    // ② 陽な仕様(意味の定義)
    assert!(env.get("peval").is_some(), "構造的インタプリタ(陽な仕様)");
    assert!(env.get("spec").is_some());
    // ③ コンパイラ
    assert!(env.get("compile").is_some(), "Pat → スタックコード TProg");
    assert!(env.get("texec").is_some(), "実行する機械");
    // ④ ∀ 適合証明(型検査済み = カーネル検証済み)
    assert!(
        env.get("compile_correct").is_some(),
        "∀ p k s. texec(compile p k) = texec k (peval p) — 前方シミュレーション"
    );
    assert!(env.get("correct").is_some(), "∀ p inp. run = spec (correct)");
    // ⑤ 問題への適合: run digitSum (c0::c1::_) = (c0-48)+(c1-48)
    assert!(
        env.get("digitSum_spec").is_some(),
        "問題「\\d\\d の和」の定義にコンパイル後の実行が ∀ で一致"
    );
}

/// ③④⑤ が揃って初めて許される実行を、Rust 側からも独立に正規化して出力を確認。
/// (refl による確定とは別経路で、実機 normalize して和を読み出す。)
#[test]
fn reads_two_digits_and_outputs_the_sum() {
    let env = ds_env();
    // (プログラム, 数字文字列, 期待する和)。文字列は ASCII コード列へ変換して入力。
    let cases: &[(&str, &str, u64)] = &[
        ("digitSum", "27", 9),
        ("digitSum", "85", 13),
        ("digitSum", "09", 9),
        ("digitSum", "99", 18), // 最大
        ("digitSum", "00", 0),  // 最小
        ("digitSum3", "123", 6),
    ];
    for (prog, digits, expected) in cases {
        // run <prog> <input ascii codes>
        let term = napp(napp(nconst("run"), nconst(prog)), ascii_list(digits));
        let out = nat_to_u64(&env, &normalize(&env, &term.lower())).expect("output is a Nat");
        assert_eq!(out, *expected, "run {prog} on {digits:?}");
    }
}

/// 数字文字列を ASCII コードの List リテラル(cons .. nil)へ。'0'=48。
fn ascii_list(digits: &str) -> NTerm {
    let mut t = nconst("nil");
    for c in digits.chars().rev() {
        let code = c as u32; // '0'(48)..'9'(57)
        t = NTerm::App(Box::new(napp(nconst("cons"), num(code))), Box::new(t));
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
