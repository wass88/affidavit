//! 健全性ゴール命題の固定生成。ユーザーは命題を選べない。
//!
//! P2 の命題(big-step 意味保存): ∀(e:Expr). Eq Nat (run (compile e)) (eval e)
//! (small-step forward simulation の代替。DECISIONS R7 / PROOF 参照)

use crate::kernel::nterm::*;

/// コンパイラ正当性のゴール型。`eval`/`compile`/`run`/`Expr` は環境にある前提。
pub fn compiler_correct() -> NTerm {
    npi(
        "e",
        nconst("Expr"),
        napps(
            nconst("Eq"),
            vec![
                nconst("Nat"),
                napp(nconst("run"), napp(nconst("compile"), nv("e"))),
                napp(nconst("eval"), nv("e")),
            ],
        ),
    )
}
