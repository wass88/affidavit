//! 健全性監査の回帰テスト(C: TCB の再点検)。
//!
//! カーネル(TCB)は「型検査を通った def = 定理」を保証する。この保証を脅かす
//! 既知の抜け穴が再発しないことを固定する。中心は「大きな帰納型を小さい宇宙へ
//! 置けてしまう」ギャップ — コンストラクタ引数の宇宙が帰納型の宇宙を超える宣言。
//! これを許すと large elimination(再帰子の動機が Sort BIG)と組み合わさり、
//! Sort0 をその要素の型へ retract でき、Girard/Hurkens 矛盾(False の証明)の
//! 前提が成立する。Coq/Agda/Lean はいずれもこの宣言を拒否する。

use compiler_proof::kernel::env::Env;
use compiler_proof::meta::base_env;
use compiler_proof::sexp;

/// 大きな帰納型(Sort0 に型 Type0 を格納)は宣言時点で拒否される。
#[test]
fn rejects_large_inductive_in_small_universe() {
    let mut env: Env = base_env();
    let bad = "(inductive Bad 0 (mk (x Type0)))";
    let r = sexp::load_str(&mut env, bad);
    assert!(
        r.is_err(),
        "large inductive `Bad : Sort0` storing `Type0` must be rejected, but it loaded"
    );
    let msg = r.unwrap_err();
    assert!(
        msg.contains("large inductive") || msg.contains("exceeding"),
        "rejection must cite the universe constraint, got: {msg}"
    );
    // 宣言が弾かれた以上、large elimination による射影も作れない(Bad 自体が無い)。
    assert!(env.get("Bad").is_none(), "Bad must not be in the env");
    assert!(env.get("Bad_rec").is_none(), "no recursor for a rejected inductive");
}

/// 正当な小さい帰納型(データのみ格納)は従来どおり宣言でき、再帰子も生成される。
#[test]
fn accepts_legitimate_small_inductive() {
    let mut env: Env = base_env();
    // Nat 上の二分木: 葉に Nat、節に左右の部分木(再帰位置)。すべて Sort0 内。
    let ok = "(inductive Tree 0 (leaf (n Nat)) (node (l Tree) (r Tree)))";
    sexp::load_str(&mut env, ok).expect("small inductive in Sort0 must be accepted");
    assert!(env.get("Tree").is_some());
    assert!(env.get("Tree_rec").is_some(), "recursor must be generated");
    assert!(env.get("leaf").is_some());
    assert!(env.get("node").is_some());
}

/// 関数型フィールド(Nat→Nat)は Sort0 に収まるので許容される(RState が依存)。
#[test]
fn accepts_function_typed_field_in_sort0() {
    let mut env: Env = base_env();
    let ok = "(inductive Box 0 (mkbox (f (-> Nat Nat)) (k Nat)))";
    sexp::load_str(&mut env, ok)
        .expect("a Nat->Nat field lives in Sort0 and must be accepted");
    assert!(env.get("Box_rec").is_some());
}
