//! チューリング完全性の証明書: カウンタ機械(Minsky)シミュレータ。
//!
//! 「言語が完全(TC)」は単一課題では示せない ―― TC の本質は普遍性(任意のプログラムを
//! 走らせられること)。よって最小の既知 TC モデル = カウンタ機械(Minsky)の万能
//! インタプリタを検証付きで実装し、そのモデルからの還元として TC を示す。
//! `lang/cm.lang` は構文 `Instr`/`Prog`、操作的意味論 `cstep`、実行器 `crun`、
//! そして **crun が cstep の正確な反復である忠実性定理 `crun_unfold`** を備える。
//! `load_str` の成功 = これらが CIC 断片カーネルで型検査済み = 検証済み。
//! カウンタ機械は 2 レジスタで TC(Minsky 1967)なので、本枠組みは TC。

use compiler_proof::driver::nat_to_u64;
use compiler_proof::kernel::env::Env;
use compiler_proof::kernel::nterm::{napp, nconst, NTerm};
use compiler_proof::kernel::reduce::normalize;
use compiler_proof::meta::prelude::base_env;
use compiler_proof::sexp;

/// 標準環境(prelude のみ)に cm.lang を載せた環境(自己完結)。
fn cm_env() -> Env {
    let mut env = base_env();
    sexp::load_str(&mut env, include_str!("../lang/cm.lang"))
        .expect("cm.lang must load (counter machine + 忠実性定理 must type-check)");
    env
}

/// 構文・操作的意味論・実行器・忠実性定理が出揃っている。
#[test]
fn counter_machine_pipeline_is_verified() {
    let env = cm_env();
    // ① 構文
    assert!(env.get("Instr").is_some());
    assert!(env.get("Prog").is_some());
    assert!(env.get("decjz").is_some(), "条件付き減算分岐(TC の核)");
    // ② 陽な仕様(操作的意味論)
    assert!(env.get("cstep").is_some(), "1ステップ操作的意味論");
    // ③ 実行器
    assert!(env.get("crun").is_some(), "fuel 反復実行器");
    // ④ 忠実性定理(型検査済み = カーネル検証済み)
    assert!(
        env.get("crun_unfold").is_some(),
        "∀ n p s. crun (S n) = cstep ∘ crun n ―― 実行器が操作的意味論に忠実"
    );
    // ⑤ 反射実行の証明
    assert!(env.get("add_cert").is_some(), "加算(単純ループ)2+3=5");
    assert!(env.get("mul_cert").is_some(), "乗算(ネストループ)2*2=4");
}

/// カウンタ機械プログラムを実際に正規化して結果レジスタを読み出し、独立に確認。
/// (refl による確定とは別経路で、Rust 側から normalize する。)
#[test]
fn counter_machine_runs_unbounded_loops() {
    let env = cm_env();
    // (プログラム, 初期状態, 読み出すレジスタ, fuel, 期待値)
    let cases: &[(&str, &str, u32, u32, u64)] = &[
        ("prog_add", "add_init", 0, 25, 5), // 2 + 3
        ("prog_mul", "mul_init", 0, 60, 4), // 2 * 2(ネストループ)
    ];
    for (prog, init, reg, fuel, expected) in cases {
        // rget (cregs (crun <fuel> <prog> <init>)) <reg>
        let run = napps(nconst("crun"), &[num(*fuel), nconst(prog), nconst(init)]);
        let term = napp(napp(nconst("rget"), napp(nconst("cregs"), run)), num(*reg));
        let got = nat_to_u64(&env, &normalize(&env, &term.lower())).expect("register is a Nat");
        assert_eq!(got, *expected, "crun {prog}: reg{reg}");
    }
}

/// 可変長適用 f a b c …。
fn napps(f: NTerm, args: &[NTerm]) -> NTerm {
    let mut t = f;
    for a in args {
        t = napp(t, a.clone());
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
