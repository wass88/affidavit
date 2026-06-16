//! cm(2カウンタ機械)→ RISC(公理1)コンパイラと、その ∀ 前方シミュレーション証明。
//!
//! esolang の規律「言語は 定義→コンパイラ→定義への証明 が揃って初めて実行できる」を、
//! cm.lang(操作的意味論 cstep + 実行器 crun + 忠実性 crun_unfold を持つ)に対して
//! 「下位機械 RISC へのコンパイラ + その正当性」で完成させたもの。
//!
//! `load_str` の成功 = 以下がすべて CIC 断片カーネルで型検査済み(= 証明として正しい):
//!  - コンパイラ cgen : 2カウンタ機械 → RISC(各命令を 4 命令ブロックへ、アドレス times i 4)
//!  - ジャンプ対応 pc 算術の核(R16–R18 の直線コード前提では不要だった部分):
//!    fetch_rapp_lo / lenR_cgen1 / fetch0..3
//!  - ブロック単位の記号実行補題: run_inc / run_dec_zero / run_dec_nz / run_hlt
//!  - 命令ごとの逐次ステップ: siminc_t/f, simhlt, simdec_t_z/nz, simdec_f_z/nz, sim1A, sim1
//!  - **トップ ∀ 定理 cmrisc_fwd_sim**: 任意の CM プログラム p・任意ステップ数 n・任意の
//!    整列初期状態で、コンパイル後 RISC 実行のレジスタ0 = カウンタ機械のカウンタ A。

use compiler_proof::driver::nat_to_u64;
use compiler_proof::kernel::env::Env;
use compiler_proof::kernel::nterm::{napp, nconst};
use compiler_proof::kernel::reduce::normalize;
use compiler_proof::meta::loader;
use compiler_proof::sexp;

fn cmrisc_env() -> Env {
    let mut env = loader::load_risc().expect("risc env");
    sexp::load_str(&mut env, include_str!("../lang/cmrisc.lang"))
        .expect("cmrisc.lang must load (cm→RISC compiler + ∀ forward simulation must type-check)");
    env
}

/// コンパイラ・操作的意味論・ジャンプ対応 fetch 補題が型検査済み。
#[test]
fn compiler_and_jump_aware_fetch_proven() {
    let env = cmrisc_env();
    assert!(env.get("cgen").is_some(), "cm→RISC compiler");
    assert!(env.get("cstep").is_some(), "cm operational spec");
    assert!(env.get("fetch_rapp_lo").is_some());
    for f in ["fetch0", "fetch1", "fetch2", "fetch3"] {
        assert!(env.get(f).is_some(), "block fetch lemma {f}");
    }
    for r in ["run_inc", "run_dec_zero", "run_dec_nz", "run_hlt"] {
        assert!(env.get(r).is_some(), "per-block execution lemma {r}");
    }
}

/// **∀ 前方シミュレーション定理**がカーネル検証済み(= cm の規律完成)。
#[test]
fn forall_forward_simulation_proven() {
    let env = cmrisc_env();
    assert!(env.get("sim1A").is_some(), "active single-step Snap simulation");
    assert!(env.get("sim1").is_some(), "single step (with halt)");
    assert!(env.get("sim").is_some(), "n-step iteration (via run_add)");
    assert!(
        env.get("cmrisc_fwd_sim").is_some(),
        "∀ n p s r. compiled RISC reg0 = counter-machine counter A — forward simulation"
    );
    assert!(env.get("demo_fwd").is_some(), "theorem applied to a concrete program");
}

/// デモプログラム(A++; A++; halt)を正規化し、コンパイル後 RISC の reg0 と
/// カウンタ機械の cA が共に 2 になることを独立に確認(refl とは別経路)。
#[test]
fn compiled_risc_matches_counter_machine() {
    let env = cmrisc_env();
    // cA (crun 5 demoCM (cmk O O O false))  ←仕様側
    let cm = napps(
        nconst("cA"),
        &[napps(
            nconst("crun"),
            &[num(5), nconst("demoCM"), cmk(0, 0, 0, "false")],
        )],
    );
    // get (rregs (run (costrun 5 demoCM (cmk O O O false)) (cgen demoCM) rinit)) O  ←実機側
    let costrun = napps(nconst("costrun"), &[num(5), nconst("demoCM"), cmk(0, 0, 0, "false")]);
    let run = napps(
        nconst("run"),
        &[costrun, napp(nconst("cgen"), nconst("demoCM")), nconst("rinit")],
    );
    let risc = napp(napp(nconst("get"), napp(nconst("rregs"), run)), num(0));

    let cm_v = nat_to_u64(&env, &normalize(&env, &cm.lower())).expect("cm value");
    let risc_v = nat_to_u64(&env, &normalize(&env, &risc.lower())).expect("risc value");
    assert_eq!(cm_v, 2, "counter machine: cA = 2 after A++;A++;halt");
    assert_eq!(risc_v, 2, "compiled RISC: reg0 = 2");
    assert_eq!(cm_v, risc_v, "spec and compiled execution agree");
}

fn napps(f: compiler_proof::kernel::nterm::NTerm, args: &[compiler_proof::kernel::nterm::NTerm]) -> compiler_proof::kernel::nterm::NTerm {
    let mut t = f;
    for a in args {
        t = napp(t, a.clone());
    }
    t
}

/// (cmk a b pc h) を組む(h は "false"/"true")。
fn cmk(a: u32, b: u32, pc: u32, h: &str) -> compiler_proof::kernel::nterm::NTerm {
    napps(nconst("cmk"), &[num(a), num(b), num(pc), nconst(h)])
}

fn num(n: u32) -> compiler_proof::kernel::nterm::NTerm {
    let mut t = nconst("O");
    for _ in 0..n {
        t = napp(nconst("S"), t);
    }
    t
}
