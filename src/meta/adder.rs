//! adder 言語(ユーザー成果物のビルダー)。本来は S 式で書くもの(P2 仕上げで loader 化)。
//! 構成: Expr(構文)/ eval(意味論)/ compile(コンパイラ)/ L0・correct(証明)。

use crate::kernel::check::check;
use crate::kernel::env::{Decl, Env};
use crate::kernel::inductive::{declare, NCtorDecl, NIndDecl};
use crate::kernel::nterm::*;
use crate::proof::goal;

/// Layer1 構文: Expr = Lit Nat | Add Expr Expr
pub fn expr_decl() -> NIndDecl {
    NIndDecl {
        name: "Expr".into(),
        sort: 0,
        ctors: vec![
            NCtorDecl {
                name: "Lit".into(),
                args: vec![("n".into(), nconst("Nat"))],
            },
            NCtorDecl {
                name: "Add".into(),
                args: vec![
                    ("a".into(), nconst("Expr")),
                    ("b".into(), nconst("Expr")),
                ],
            },
        ],
    }
}

/// Layer1 意味論: eval e = Expr_rec (λ_.Nat) (λn.n) (λa b ihA ihB. plus ihA ihB) e
pub fn eval_def() -> (NTerm, NTerm) {
    let ty = npi("e", nconst("Expr"), nconst("Nat"));
    let body = nlam(
        "e",
        nconst("Expr"),
        napps(
            nconst("Expr_rec"),
            vec![
                nlam("_", nconst("Expr"), nconst("Nat")),
                nlam("n", nconst("Nat"), nv("n")),
                nlam(
                    "a",
                    nconst("Expr"),
                    nlam(
                        "b",
                        nconst("Expr"),
                        nlam(
                            "ihA",
                            nconst("Nat"),
                            nlam(
                                "ihB",
                                nconst("Nat"),
                                napps(nconst("plus"), vec![nv("ihA"), nv("ihB")]),
                            ),
                        ),
                    ),
                ),
                nv("e"),
            ],
        ),
    );
    (ty, body)
}

fn iadd_inil() -> NTerm {
    napps(nconst("icons"), vec![nconst("addop"), nconst("inil")])
}

/// Layer2 コンパイラ(正しい版):
/// compile e = Expr_rec (λ_.ICode) (λn. icons(push n) inil)
///                       (λa b ihA ihB. iapp ihA (iapp ihB (icons addop inil))) e
pub fn compile_def() -> (NTerm, NTerm) {
    let ty = npi("e", nconst("Expr"), nconst("ICode"));
    let f_add = nlam(
        "a",
        nconst("Expr"),
        nlam(
            "b",
            nconst("Expr"),
            nlam(
                "ihA",
                nconst("ICode"),
                nlam(
                    "ihB",
                    nconst("ICode"),
                    napps(
                        nconst("iapp"),
                        vec![
                            nv("ihA"),
                            napps(nconst("iapp"), vec![nv("ihB"), iadd_inil()]),
                        ],
                    ),
                ),
            ),
        ),
    );
    let body = nlam(
        "e",
        nconst("Expr"),
        napps(
            nconst("Expr_rec"),
            vec![
                nlam("_", nconst("Expr"), nconst("ICode")),
                nlam(
                    "n",
                    nconst("Nat"),
                    napps(
                        nconst("icons"),
                        vec![napp(nconst("push"), nv("n")), nconst("inil")],
                    ),
                ),
                f_add,
                nv("e"),
            ],
        ),
    );
    (ty, body)
}

/// 誤ったコンパイラ(Add で右オペランドを捨てる)。証明が通らないことの実証用。
pub fn compile_def_bogus() -> (NTerm, NTerm) {
    let ty = npi("e", nconst("Expr"), nconst("ICode"));
    let f_add = nlam(
        "a",
        nconst("Expr"),
        nlam(
            "b",
            nconst("Expr"),
            nlam(
                "ihA",
                nconst("ICode"),
                nlam("ihB", nconst("ICode"), nv("ihA")), // ihB を捨てる = バグ
            ),
        ),
    );
    let body = nlam(
        "e",
        nconst("Expr"),
        napps(
            nconst("Expr_rec"),
            vec![
                nlam("_", nconst("Expr"), nconst("ICode")),
                nlam(
                    "n",
                    nconst("Nat"),
                    napps(
                        nconst("icons"),
                        vec![napp(nconst("push"), nv("n")), nconst("inil")],
                    ),
                ),
                f_add,
                nv("e"),
            ],
        ),
    );
    (ty, body)
}

// --- 証明補題 ---

fn eqlist(x: NTerm, y: NTerm) -> NTerm {
    napps(nconst("Eq"), vec![nconst("List"), x, y])
}
fn runp(c: NTerm, s: NTerm) -> NTerm {
    napps(nconst("run'"), vec![c, s])
}
fn cons(h: NTerm, t: NTerm) -> NTerm {
    napps(nconst("cons"), vec![h, t])
}
fn evalc(e: NTerm) -> NTerm {
    napp(nconst("eval"), e)
}
fn compilec(e: NTerm) -> NTerm {
    napp(nconst("compile"), e)
}

/// L0: ∀(e:Expr)(s:List). Eq List (run' (compile e) s) (cons (eval e) s)
pub fn l0_def() -> (NTerm, NTerm) {
    let ty = npi(
        "e",
        nconst("Expr"),
        npi(
            "s",
            nconst("List"),
            eqlist(runp(compilec(nv("e")), nv("s")), cons(evalc(nv("e")), nv("s"))),
        ),
    );

    // 動機 M = λe. Π(s:List). Eq List (run'(compile e)s)(cons(eval e)s)
    let mot = nlam(
        "e",
        nconst("Expr"),
        npi(
            "s",
            nconst("List"),
            eqlist(runp(compilec(nv("e")), nv("s")), cons(evalc(nv("e")), nv("s"))),
        ),
    );

    // f_Lit = λn s. refl List (cons n s)
    let f_lit = nlam(
        "n",
        nconst("Nat"),
        nlam(
            "s",
            nconst("List"),
            napps(nconst("refl"), vec![nconst("List"), cons(nv("n"), nv("s"))]),
        ),
    );

    // f_Add = λa b iha ihb s. <equational chain>
    let s = nv("s");
    let ca = compilec(nv("a"));
    let cbf = compilec(nv("b"));
    let iaddil = iadd_inil();
    let cb = napps(nconst("iapp"), vec![cbf.clone(), iaddil.clone()]);

    let t0 = runp(napps(nconst("iapp"), vec![ca.clone(), cb.clone()]), s.clone());
    let t1 = runp(cb.clone(), runp(ca.clone(), s.clone()));
    let t2 = runp(cb.clone(), cons(evalc(nv("a")), s.clone()));
    let t3 = runp(iaddil.clone(), runp(cbf.clone(), cons(evalc(nv("a")), s.clone())));
    let t4 = runp(
        iaddil.clone(),
        cons(evalc(nv("b")), cons(evalc(nv("a")), s.clone())),
    );
    let t5 = cons(
        evalc(napps(nconst("Add"), vec![nv("a"), nv("b")])),
        s.clone(),
    );

    let run_cb = napp(nconst("run'"), cb.clone());
    let run_iaddil = napp(nconst("run'"), iaddil.clone());

    let cong = |b1, b2, e| {
        napps(
            nconst("cong"),
            vec![nconst("List"), nconst("List"), b1, b2, e],
        )
    };
    let _ = &cong; // silence if unused pattern changes

    let e01 = napps(nconst("run'_app"), vec![ca.clone(), cb.clone(), s.clone()]);
    let e12 = napps(
        nconst("cong"),
        vec![
            nconst("List"),
            nconst("List"),
            run_cb.clone(),
            runp(ca.clone(), s.clone()),
            cons(evalc(nv("a")), s.clone()),
            napp(nv("iha"), s.clone()),
        ],
    );
    let e23 = napps(
        nconst("run'_app"),
        vec![cbf.clone(), iaddil.clone(), cons(evalc(nv("a")), s.clone())],
    );
    let e34 = napps(
        nconst("cong"),
        vec![
            nconst("List"),
            nconst("List"),
            run_iaddil.clone(),
            runp(cbf.clone(), cons(evalc(nv("a")), s.clone())),
            cons(evalc(nv("b")), cons(evalc(nv("a")), s.clone())),
            napp(nv("ihb"), cons(evalc(nv("a")), s.clone())),
        ],
    );
    let e45 = napps(nconst("refl"), vec![nconst("List"), t5.clone()]);

    let trans = |x, y, z, p, q| napps(nconst("trans"), vec![nconst("List"), x, y, z, p, q]);
    let chain = trans(
        t0.clone(),
        t1.clone(),
        t5.clone(),
        e01,
        trans(
            t1.clone(),
            t2.clone(),
            t5.clone(),
            e12,
            trans(
                t2.clone(),
                t3.clone(),
                t5.clone(),
                e23,
                trans(t3.clone(), t4.clone(), t5.clone(), e34, e45),
            ),
        ),
    );

    let f_add = nlam(
        "a",
        nconst("Expr"),
        nlam(
            "b",
            nconst("Expr"),
            nlam(
                "iha",
                npi(
                    "s",
                    nconst("List"),
                    eqlist(runp(ca.clone(), nv("s")), cons(evalc(nv("a")), nv("s"))),
                ),
                nlam(
                    "ihb",
                    npi(
                        "s",
                        nconst("List"),
                        eqlist(runp(cbf.clone(), nv("s")), cons(evalc(nv("b")), nv("s"))),
                    ),
                    nlam("s", nconst("List"), chain),
                ),
            ),
        ),
    );

    let body = nlam(
        "e",
        nconst("Expr"),
        napps(nconst("Expr_rec"), vec![mot, f_lit, f_add, nv("e")]),
    );
    (ty, body)
}

fn cdef(env: &mut Env, name: &str, ty: NTerm, body: NTerm) -> Result<(), String> {
    let tyt = ty.lower();
    let bt = body.lower();
    check(env, &mut Vec::new(), &bt, &tyt).map_err(|e| format!("`{}`: {}", name, e))?;
    env.insert(name, Decl::Def { ty: tyt, body: bt });
    Ok(())
}

/// 証明済み adder を環境へ導入する。
/// 言語(Expr/eval)・コンパイラ(compile)を入れ、補題 L0 と主定理 compiler_correct を
/// 固定ゴールに対して型検査する。`correct=false` なら誤コンパイラで証明が失敗する。
pub fn install(env: &mut Env, correct: bool) -> Result<(), String> {
    declare(env, &expr_decl())?;
    let (ety, eb) = eval_def();
    cdef(env, "eval", ety, eb)?;
    let (cty, cb) = if correct {
        compile_def()
    } else {
        compile_def_bogus()
    };
    cdef(env, "compile", cty, cb)?;

    // proof
    let (l0t, l0b) = l0_def();
    cdef(env, "L0", l0t, l0b)?;
    let (ct, cbody) = correct_def();
    // 主定理を固定ゴールに対して検証してから登録。
    check(env, &mut Vec::new(), &cbody.lower(), &goal::compiler_correct().lower())
        .map_err(|e| format!("compiler_correct: {}", e))?;
    cdef(env, "compiler_correct", ct, cbody)?;
    Ok(())
}

/// compiler_correct: ∀(e:Expr). Eq Nat (run (compile e)) (eval e)
/// 証明 = λe. cong List Nat head (run'(compile e) nil)(cons(eval e) nil)(L0 e nil)
pub fn correct_def() -> (NTerm, NTerm) {
    let ty = npi(
        "e",
        nconst("Expr"),
        napps(
            nconst("Eq"),
            vec![
                nconst("Nat"),
                napp(nconst("run"), compilec(nv("e"))),
                evalc(nv("e")),
            ],
        ),
    );
    let body = nlam(
        "e",
        nconst("Expr"),
        napps(
            nconst("cong"),
            vec![
                nconst("List"),
                nconst("Nat"),
                nconst("head"),
                runp(compilec(nv("e")), nconst("nil")),
                cons(evalc(nv("e")), nconst("nil")),
                napps(nconst("L0"), vec![nv("e"), nconst("nil")]),
            ],
        ),
    );
    (ty, body)
}
