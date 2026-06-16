//! P3 DoD: メタコンパイラが ⟦·⟧_user の出力を実機 Layer0 へ展開し、P0 VM 上で正しく動く。

use compiler_proof::driver;
use compiler_proof::kernel::env::Env;
use compiler_proof::meta::{adder, base_env};

fn proven_env() -> Env {
    let mut env = base_env();
    adder::install(&mut env, true).expect("adder must be provable");
    env
}

/// 証明済みコンパイラの出力が実機レジスタマシン上で 1+2+3 = 6 を出す。
#[test]
fn native_runs_on_real_vm() {
    let env = proven_env();
    assert_eq!(driver::run_program_native(&env, "1+2+3").unwrap(), vec![6]);
    assert_eq!(driver::run_program_native(&env, "9+9+9+9").unwrap(), vec![36]);
    assert_eq!(driver::run_program_native(&env, "7").unwrap(), vec![7]);
}

/// 実機実行と CIC モデル run が一致(メタコンパイラの意味保存の経験的確認)。
#[test]
fn native_matches_cic_model() {
    let env = proven_env();
    for p in ["0", "5", "1+2+3", "2+2", "9+9+9+9", "3+4+5+6", "10+20+30"] {
        let model = driver::run_program(&env, p).unwrap();
        let native = driver::run_program_native(&env, p).unwrap();
        assert_eq!(native, vec![model as i64], "mismatch for `{}`", p);
    }
}
