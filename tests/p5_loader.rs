//! P5 (残課題1): S 式ローダ。
//! ユーザー成果物(.lang/.compiler/.proof)をファイル/文字列から読み、
//! 固定ゴールに対する証明検査を経て初めて実行できることを確認する。

use compiler_proof::driver;
use compiler_proof::kernel::env::Env;
use compiler_proof::meta::loader;
use std::path::PathBuf;

fn lang_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lang")
}

/// Env が Debug 非実装なので Result を文字列エラーへ畳む。
fn expect_err(r: Result<Env, String>) -> String {
    match r {
        Ok(_) => panic!("expected an error but loading succeeded"),
        Err(e) => e,
    }
}

/// 正しい adder をファイルから読み、証明合格 → CIC 評価で 1+2+3 = 6。
#[test]
fn load_adder_from_files_and_run() {
    let d = lang_dir();
    let env = loader::load_files(&[
        d.join("adder.lang"),
        d.join("adder.compiler"),
        d.join("adder.proof"),
    ])
    .expect("correct adder must load and verify");

    assert_eq!(driver::run_program(&env, "1+2+3").unwrap(), 6);
    assert_eq!(driver::run_program(&env, "9+9+9+9").unwrap(), 36);
}

/// 埋め込みソースでも同じく成功する。
#[test]
fn load_adder_embedded() {
    let env = loader::load_adder(true).expect("embedded adder must verify");
    assert_eq!(driver::run_program(&env, "2+2").unwrap(), 4);
}

/// 誤コンパイラ(右オペランドを捨てる)はロード時に証明 L0 が型検査を通らず拒否される。
#[test]
fn bogus_compiler_is_rejected() {
    let d = lang_dir();
    let err = expect_err(loader::load_files(&[
        d.join("adder.lang"),
        d.join("adder_bogus.compiler"),
        d.join("adder.proof"),
    ]));
    // 証明(L0 もしくは compiler_correct)が通らないことが理由。
    assert!(
        err.contains("L0") || err.contains("compiler_correct") || err.contains("goal"),
        "unexpected error: {}",
        err
    );
}

/// 証明ファイルを与えなければ(compiler_correct 不在)実行は許可されない。
#[test]
fn missing_proof_is_rejected() {
    let srcs = loader::adder_sources(true);
    // .lang と .compiler のみ(.proof を渡さない)
    let err = expect_err(loader::load_sources(&srcs[..2]));
    assert!(err.contains("compiler_correct"), "unexpected: {}", err);
}

/// ファイルから読んだ環境と Rust ビルダー環境が同じ結果を出す(整合性)。
#[test]
fn loader_matches_rust_builder() {
    use compiler_proof::meta::{adder, base_env};
    let mut rust_env = base_env();
    adder::install(&mut rust_env, true).unwrap();
    let loaded = loader::load_adder(true).unwrap();

    for p in ["0", "5", "1+2+3", "3+4+5+6", "9+9+9+9"] {
        assert_eq!(
            driver::run_program(&rust_env, p).unwrap(),
            driver::run_program(&loaded, p).unwrap(),
            "mismatch on `{}`",
            p
        );
    }
}

