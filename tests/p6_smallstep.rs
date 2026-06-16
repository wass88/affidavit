//! P6 (残課題3): small-step 操作的意味論と forward simulation。
//!
//! - 型レベル: `sstep_run`(small-step ⇔ big-step)と adder の `forward_sim` が
//!   カーネルの型検査を通る(load_adder が forward_sim を含むため検証済み)。
//! - 計算レベル: CIC 評価器で small-step 機械を実際に走らせ、コンパイル結果を
//!   空スタックから `codelen` ステップ進めると最終設定 `conf inil (cons v nil)` に
//!   到達することを確認する(forward simulation を計算で裏取り)。

use compiler_proof::driver::{nat_to_u64, parse_prog};
use compiler_proof::kernel::env::Env;
use compiler_proof::kernel::nterm::*;
use compiler_proof::kernel::reduce::normalize;
use compiler_proof::kernel::term::{show, spine, Term};
use compiler_proof::meta::loader;

fn env() -> Env {
    loader::load_adder(true).expect("adder (incl. forward_sim) must verify")
}

/// `nsteps (codelen (compile e)) (conf (compile e) nil)` を正規化し、
/// `conf inil (cons <eval e> nil)` の形か検証する。
#[test]
fn smallstep_runs_to_final_config() {
    let env = env();
    for (p, expect) in [("0", 0u64), ("5", 5), ("1+2+3", 6), ("9+9+9+9", 36)] {
        let e = parse_prog(p).unwrap();
        let compile_e = napp(nconst("compile"), e.clone());
        // nsteps (codelen ⟦e⟧) (conf ⟦e⟧ nil)
        let cfg = napps(
            nconst("nsteps"),
            vec![
                napp(nconst("codelen"), compile_e.clone()),
                napps(nconst("conf"), vec![compile_e, nconst("nil")]),
            ],
        );
        let nf = normalize(&env, &cfg.lower());

        // 期待形: conf inil (cons <n> nil)
        let (h, args) = spine(&nf);
        assert!(
            matches!(&h, Term::Const(c) if c == "conf"),
            "head not conf for `{}`: {}",
            p,
            show(&nf)
        );
        assert_eq!(args.len(), 2, "conf arity for `{}`: {}", p, show(&nf));
        // 残りコードは空(inil)= 停止に到達している
        let (ch, _) = spine(&args[0]);
        assert!(
            matches!(&ch, Term::Const(c) if c == "inil"),
            "code not exhausted for `{}`: {}",
            p,
            show(&args[0])
        );
        // スタックは [v]: cons v nil で v = eval e
        let (sh, sargs) = spine(&args[1]);
        assert!(
            matches!(&sh, Term::Const(c) if c == "cons") && sargs.len() == 2,
            "stack not singleton for `{}`: {}",
            p,
            show(&args[1])
        );
        let v = nat_to_u64(&env, &sargs[0]).expect("value is a numeral");
        assert_eq!(v, expect, "wrong final value for `{}`", p);
        // 末尾は nil
        let (nh, _) = spine(&sargs[1]);
        assert!(matches!(&nh, Term::Const(c) if c == "nil"));
    }
}

/// codelen は命令本数。1 ステップ手前ではまだ最終に達していない(本当に逐次実行している)。
#[test]
fn one_step_short_is_not_final() {
    let env = env();
    // 1+2: ⟦⟧ = [push1, push2, addop] → codelen 3
    let e = parse_prog("1+2").unwrap();
    let compile_e = napp(nconst("compile"), e);

    // codelen を整数で取得
    let cl = normalize(&env, &napp(nconst("codelen"), compile_e.clone()).lower());
    let cl_n = nat_to_u64(&env, &cl).unwrap();
    assert_eq!(cl_n, 3, "1+2 compiles to 3 instructions");

    // (codelen - 1) ステップでは残りコードが空でない
    let pred = nat_lit(cl_n - 1);
    let cfg = napps(
        nconst("nsteps"),
        vec![
            pred,
            napps(nconst("conf"), vec![compile_e, nconst("nil")]),
        ],
    );
    let nf = normalize(&env, &cfg.lower());
    let (_, args) = spine(&nf);
    let (ch, _) = spine(&args[0]);
    assert!(
        !matches!(&ch, Term::Const(c) if c == "inil"),
        "should NOT be final one step early: {}",
        show(&nf)
    );
}

fn nat_lit(n: u64) -> NTerm {
    let mut t = nconst("O");
    for _ in 0..n {
        t = napp(nconst("S"), t);
    }
    t
}
