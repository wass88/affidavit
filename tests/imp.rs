//! ループ+メモリ付き命令型言語 imp の「∀ コンパイラ適合」証明。
//!
//! bf.lang は「プログラムを1本ずつ正規化して出力を refl で確定する」反射実行
//! (= per-instance 検証)だった。ここで検証するのはそれより強い ∀ 主張:
//!
//!   compileS_correct : ∀ fuel s m. Eq Mem (texec fuel (compileS s) m) (seval fuel s m)
//!
//! = 「コンパイラ compileS で落としたコードの実行は、陽な仕様 seval/aeval が定める
//!    意味と常に一致する」前方シミュレーション定理。`load_str` が成功する
//!    = この定理がカーネル(CIC 断片 + 再帰子)で型検査を通った = 検証済み。

use compiler_proof::driver::nat_to_u64;
use compiler_proof::kernel::env::Env;
use compiler_proof::kernel::nterm::{napp, nconst, NTerm};
use compiler_proof::kernel::reduce::normalize;
use compiler_proof::meta::loader;
use compiler_proof::sexp;

/// risc 環境(arith/prelude を含む)に imp.lang を載せた環境。
/// この `load_str` の成功 = compileS_correct(∀ 適合定理)が型検査を通った証拠。
fn imp_env() -> Env {
    let mut env = loader::load_risc().expect("base risc env must load");
    sexp::load_str(&mut env, include_str!("../lang/imp.lang"))
        .expect("imp.lang must load (∀ compiler-conformance theorem must type-check)");
    env
}

/// 言語・仕様・コンパイラ・∀ 適合定理が出揃っている。
#[test]
fn kernel_proves_compiler_conformance() {
    let env = imp_env();
    // 式とその仕様・下げ(スタックマシン)。
    assert!(env.get("AExp").is_some());
    assert!(env.get("aeval").is_some(), "explicit spec for expressions");
    assert!(env.get("compileA").is_some(), "expression lowering to stack code");
    assert!(env.get("srun").is_some());
    // 文とその仕様・コンパイラ。
    assert!(env.get("Stmt").is_some());
    assert!(env.get("seval").is_some(), "explicit spec for statements (with while)");
    assert!(env.get("TStmt").is_some());
    assert!(env.get("texec").is_some());
    assert!(env.get("compileS").is_some(), "the compiler under verification");
    // ∀ コンパイラ適合定理(型検査を通っている = カーネル検証済み)。
    assert!(
        env.get("compileA_correct").is_some(),
        "∀ a k stk m. srun(compileA a k) = srun k (aeval a :: stk)"
    );
    assert!(
        env.get("compileS_correct").is_some(),
        "∀ fuel s m. texec(compileS s) = seval s — the forward-simulation theorem"
    );
}

/// 具体プログラム(while ループ付き)を仕様 seval とコンパイル後 texec の双方で
/// 正規化し、結果メモリの番地1が 6 になることを独立に確認(refl とは別経路)。
#[test]
fn spec_and_compiled_agree_on_demo() {
    let env = imp_env();
    // get (seval 40 demoProg zeroMem) 1  と  get (texec 40 (compileS demoProg) zeroMem) 1
    let spec = build_get(napps(
        nconst("seval"),
        vec![num(40), nconst("demoProg"), nconst("zeroMem")],
    ));
    let comp = build_get(napps(
        nconst("texec"),
        vec![
            num(40),
            napp(nconst("compileS"), nconst("demoProg")),
            nconst("zeroMem"),
        ],
    ));
    let spec_v = nat_to_u64(&env, &normalize(&env, &spec.lower())).expect("spec result is a Nat");
    let comp_v = nat_to_u64(&env, &normalize(&env, &comp.lower())).expect("comp result is a Nat");
    assert_eq!(spec_v, 6, "seval: m[1] must be 6 after the loop");
    assert_eq!(comp_v, 6, "texec(compileS ..): m[1] must be 6 after the loop");
    assert_eq!(spec_v, comp_v, "spec and compiled execution must agree");
}

/// 反射確認の cert 群(型検査済み)が登録されている。
#[test]
fn demo_certs_present() {
    let env = imp_env();
    assert!(env.get("demoProg").is_some());
    assert!(env.get("demo_spec_cert").is_some(), "seval demo => m[1]=6");
    assert!(env.get("demo_comp_cert").is_some(), "texec(compileS) demo => m[1]=6");
    assert!(env.get("bcong").is_some(), "Bool_rec congruence used in the while case");
}

/// `get <mem> 1` の項を組む。
fn build_get(mem: NTerm) -> NTerm {
    napps(nconst("get"), vec![mem, num(1)])
}

/// 可変長適用 f a b c ...。
fn napps(f: NTerm, args: Vec<NTerm>) -> NTerm {
    let mut t = f;
    for a in args {
        t = napp(t, a);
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
