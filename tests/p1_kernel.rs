//! P1 DoD: CIC カーネルが計算・等式・構造帰納・positivity を正しく扱う。

use compiler_proof::kernel::check::check;
use compiler_proof::kernel::env::{Decl, Env};
use compiler_proof::kernel::inductive::{declare, install_equality, NCtorDecl, NIndDecl};
use compiler_proof::kernel::nterm::*;
use compiler_proof::kernel::reduce::{conv, normalize};

/// 自然数リテラル S(S(...O))。
fn nat(n: u32) -> NTerm {
    let mut t = nconst("O");
    for _ in 0..n {
        t = napp(nconst("S"), t);
    }
    t
}

fn ind_nat() -> NIndDecl {
    NIndDecl {
        name: "Nat".into(),
        sort: 0,
        ctors: vec![
            NCtorDecl {
                name: "O".into(),
                args: vec![],
            },
            NCtorDecl {
                name: "S".into(),
                args: vec![("n".into(), nconst("Nat"))],
            },
        ],
    }
}

fn ind_expr() -> NIndDecl {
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

/// 定義を型検査して環境へ登録。
fn define(env: &mut Env, name: &str, ty: NTerm, body: NTerm) {
    let tyt = ty.lower();
    let bt = body.lower();
    check(env, &mut Vec::new(), &bt, &tyt)
        .unwrap_or_else(|e| panic!("define `{}` failed: {}", name, e));
    env.insert(name, Decl::Def { ty: tyt, body: bt });
}

/// Nat/Expr/plus/eval/cong + 等式を備えた環境。
fn prelude() -> Env {
    let mut env = Env::new();
    install_equality(&mut env);
    declare(&mut env, &ind_nat()).expect("declare Nat");
    declare(&mut env, &ind_expr()).expect("declare Expr");

    // plus m n = Nat_rec (λ_.Nat) n (λk ih. S ih) m
    define(
        &mut env,
        "plus",
        npi("m", nconst("Nat"), npi("n", nconst("Nat"), nconst("Nat"))),
        nlam(
            "m",
            nconst("Nat"),
            nlam(
                "n",
                nconst("Nat"),
                napps(
                    nconst("Nat_rec"),
                    vec![
                        nlam("_", nconst("Nat"), nconst("Nat")),
                        nv("n"),
                        nlam(
                            "k",
                            nconst("Nat"),
                            nlam("ih", nconst("Nat"), napp(nconst("S"), nv("ih"))),
                        ),
                        nv("m"),
                    ],
                ),
            ),
        ),
    );

    // cong A B f a b e : Eq B (f a) (f b)
    let eq = |a: NTerm, x: NTerm, y: NTerm| napps(nconst("Eq"), vec![a, x, y]);
    define(
        &mut env,
        "cong",
        npi(
            "A",
            nsort(0),
            npi(
                "B",
                nsort(0),
                npi(
                    "f",
                    arr(nv("A"), nv("B")),
                    npi(
                        "a",
                        nv("A"),
                        npi(
                            "b",
                            nv("A"),
                            arr(
                                eq(nv("A"), nv("a"), nv("b")),
                                eq(nv("B"), napp(nv("f"), nv("a")), napp(nv("f"), nv("b"))),
                            ),
                        ),
                    ),
                ),
            ),
        ),
        nlam(
            "A",
            nsort(0),
            nlam(
                "B",
                nsort(0),
                nlam(
                    "f",
                    arr(nv("A"), nv("B")),
                    nlam(
                        "a",
                        nv("A"),
                        nlam(
                            "b",
                            nv("A"),
                            nlam(
                                "e",
                                eq(nv("A"), nv("a"), nv("b")),
                                napps(
                                    nconst("J"),
                                    vec![
                                        nv("A"),
                                        nv("a"),
                                        // motive λ(b2:A)(_:Eq A a b2). Eq B (f a)(f b2)
                                        nlam(
                                            "b2",
                                            nv("A"),
                                            nlam(
                                                "_",
                                                eq(nv("A"), nv("a"), nv("b2")),
                                                eq(
                                                    nv("B"),
                                                    napp(nv("f"), nv("a")),
                                                    napp(nv("f"), nv("b2")),
                                                ),
                                            ),
                                        ),
                                        // h : Eq B (f a)(f a)
                                        napps(nconst("refl"), vec![nv("B"), napp(nv("f"), nv("a"))]),
                                        nv("b"),
                                        nv("e"),
                                    ],
                                ),
                            ),
                        ),
                    ),
                ),
            ),
        ),
    );

    // eval e = Expr_rec (λ_.Nat) (λn.n) (λa b ihA ihB. plus ihA ihB) e
    define(
        &mut env,
        "eval",
        npi("e", nconst("Expr"), nconst("Nat")),
        nlam(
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
        ),
    );

    env
}

#[test]
fn plus_computes() {
    let env = prelude();
    let lhs = napps(nconst("plus"), vec![nat(1), nat(2)]).lower();
    let nf = normalize(&env, &lhs);
    assert!(conv(&env, &nf, &nat(3).lower()), "1+2 should be 3");
}

#[test]
fn eval_expr_computes() {
    let env = prelude();
    // eval (Add (Lit 1) (Add (Lit 2) (Lit 3))) = 6
    let e = napp(
        nconst("eval"),
        napps(
            nconst("Add"),
            vec![
                napp(nconst("Lit"), nat(1)),
                napps(
                    nconst("Add"),
                    vec![napp(nconst("Lit"), nat(2)), napp(nconst("Lit"), nat(3))],
                ),
            ],
        ),
    )
    .lower();
    let nf = normalize(&env, &e);
    assert!(conv(&env, &nf, &nat(6).lower()), "eval should be 6");
}

#[test]
fn refl_typechecks() {
    let env = prelude();
    let goal = napps(nconst("Eq"), vec![nconst("Nat"), nat(3), nat(3)]).lower();
    let proof = napps(nconst("refl"), vec![nconst("Nat"), nat(3)]).lower();
    check(&env, &mut Vec::new(), &proof, &goal).expect("refl : Eq Nat 3 3");
}

/// 本物の帰納法: ∀n. plus n O = n。
fn plus_n_o_goal() -> NTerm {
    npi(
        "n",
        nconst("Nat"),
        napps(
            nconst("Eq"),
            vec![
                nconst("Nat"),
                napps(nconst("plus"), vec![nv("n"), nconst("O")]),
                nv("n"),
            ],
        ),
    )
}

#[test]
fn plus_n_o_proof_typechecks() {
    let env = prelude();
    let eqp = |x: NTerm, y: NTerm| {
        napps(
            nconst("Eq"),
            vec![
                nconst("Nat"),
                napps(nconst("plus"), vec![x, nconst("O")]),
                y,
            ],
        )
    };
    // motive λn'. Eq Nat (plus n' O) n'
    let motive = nlam("n2", nconst("Nat"), eqp(nv("n2"), nv("n2")));
    // base : Eq Nat (plus O O) O  ≡ refl Nat O
    let base = napps(nconst("refl"), vec![nconst("Nat"), nconst("O")]);
    // step : Π(k)(ih: plus k O = k). plus (S k) O = S k
    let step = nlam(
        "k",
        nconst("Nat"),
        nlam(
            "ih",
            eqp(nv("k"), nv("k")),
            napps(
                nconst("cong"),
                vec![
                    nconst("Nat"),
                    nconst("Nat"),
                    nconst("S"),
                    napps(nconst("plus"), vec![nv("k"), nconst("O")]),
                    nv("k"),
                    nv("ih"),
                ],
            ),
        ),
    );
    let proof = nlam(
        "n",
        nconst("Nat"),
        napps(nconst("Nat_rec"), vec![motive, base, step, nv("n")]),
    );
    check(&env, &mut Vec::new(), &proof.lower(), &plus_n_o_goal().lower())
        .expect("induction proof of plus_n_O");
}

#[test]
fn bogus_plus_n_o_proof_rejected() {
    let env = prelude();
    // 誤証明: λn. refl Nat n は plus n O = n を示せない(plus n O は n に簡約されない)。
    let bogus = nlam(
        "n",
        nconst("Nat"),
        napps(nconst("refl"), vec![nconst("Nat"), nv("n")]),
    );
    let r = check(&env, &mut Vec::new(), &bogus.lower(), &plus_n_o_goal().lower());
    assert!(r.is_err(), "bogus proof must be rejected, got {:?}", r);
}

#[test]
fn positivity_violation_rejected() {
    let mut env = Env::new();
    install_equality(&mut env);
    // Bad with ctor mk : (Bad → Bad) → Bad  ── 負の出現
    let bad = NIndDecl {
        name: "Bad".into(),
        sort: 0,
        ctors: vec![NCtorDecl {
            name: "mk".into(),
            args: vec![("f".into(), arr(nconst("Bad"), nconst("Bad")))],
        }],
    };
    let r = declare(&mut env, &bad);
    assert!(r.is_err(), "negative occurrence must be rejected");
}
