//! システム提供の標準環境(検証済みライブラリ)。
//! ユーザーが書くのは Layer1(意味論)・Layer2(コンパイラ)・proof のみ。
//! ここで与えるもの:
//!   - 等式 Eq/refl/J と補題 cong/sym/trans
//!   - 自然数 Nat と plus/times
//!   - リスト List(Nat 要素)と head
//!   - Layer0 スタックマシンの CIC 内モデル: Instr(push/addop/mulop)/ICode/iapp/exec/run'/run
//!   - 補題 run'_app(コンパイラ正当性の鍵)
//!   - small-step 機械(Config/step/nsteps/codelen)と補題 sstep_run(lang/smallstep.lang)
//!
//! これらはすべてカーネルで型検査され、健全性が機械保証される。

use crate::kernel::check::check;
use crate::kernel::env::{Decl, Env};
use crate::kernel::inductive::{declare, install_equality, NCtorDecl, NIndDecl};
use crate::kernel::nterm::*;

pub(crate) fn def(env: &mut Env, name: &str, ty: NTerm, body: NTerm) {
    let tyt = ty.lower();
    let bt = body.lower();
    check(env, &mut Vec::new(), &bt, &tyt)
        .unwrap_or_else(|e| panic!("prelude def `{}` failed:\n{}", name, e));
    env.insert(name, Decl::Def { ty: tyt, body: bt });
}

/// Eq A x y
pub fn eqt(a: NTerm, x: NTerm, y: NTerm) -> NTerm {
    napps(nconst("Eq"), vec![a, x, y])
}
/// 自然数リテラル
pub fn nat(n: u64) -> NTerm {
    let mut t = nconst("O");
    for _ in 0..n {
        t = napp(nconst("S"), t);
    }
    t
}

/// 標準環境を構築する。
pub fn base_env() -> Env {
    let mut env = Env::new();
    install_equality(&mut env);

    // --- Nat ---
    declare(
        &mut env,
        &NIndDecl {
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
        },
    )
    .expect("Nat");

    // plus m n = Nat_rec (λ_.Nat) n (λk ih. S ih) m
    def(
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

    // times m n = Nat_rec (λ_.Nat) O (λk ih. plus n ih) m  (= m*n)
    def(
        &mut env,
        "times",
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
                        nconst("O"),
                        nlam(
                            "k",
                            nconst("Nat"),
                            nlam(
                                "ih",
                                nconst("Nat"),
                                napps(nconst("plus"), vec![nv("n"), nv("ih")]),
                            ),
                        ),
                        nv("m"),
                    ],
                ),
            ),
        ),
    );

    // --- 等式補題 ---
    // cong A B f a b e : Eq B (f a) (f b)
    def(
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
                                eqt(nv("A"), nv("a"), nv("b")),
                                eqt(nv("B"), napp(nv("f"), nv("a")), napp(nv("f"), nv("b"))),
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
                                eqt(nv("A"), nv("a"), nv("b")),
                                napps(
                                    nconst("J"),
                                    vec![
                                        nv("A"),
                                        nv("a"),
                                        nlam(
                                            "b2",
                                            nv("A"),
                                            nlam(
                                                "_",
                                                eqt(nv("A"), nv("a"), nv("b2")),
                                                eqt(
                                                    nv("B"),
                                                    napp(nv("f"), nv("a")),
                                                    napp(nv("f"), nv("b2")),
                                                ),
                                            ),
                                        ),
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

    // trans A a b c : Eq A a b → Eq A b c → Eq A a c
    def(
        &mut env,
        "trans",
        npi(
            "A",
            nsort(0),
            npi(
                "a",
                nv("A"),
                npi(
                    "b",
                    nv("A"),
                    npi(
                        "c",
                        nv("A"),
                        arr(
                            eqt(nv("A"), nv("a"), nv("b")),
                            arr(eqt(nv("A"), nv("b"), nv("c")), eqt(nv("A"), nv("a"), nv("c"))),
                        ),
                    ),
                ),
            ),
        ),
        nlam(
            "A",
            nsort(0),
            nlam(
                "a",
                nv("A"),
                nlam(
                    "b",
                    nv("A"),
                    nlam(
                        "c",
                        nv("A"),
                        nlam(
                            "e1",
                            eqt(nv("A"), nv("a"), nv("b")),
                            nlam(
                                "e2",
                                eqt(nv("A"), nv("b"), nv("c")),
                                napps(
                                    nconst("J"),
                                    vec![
                                        nv("A"),
                                        nv("b"),
                                        nlam(
                                            "c2",
                                            nv("A"),
                                            nlam(
                                                "_",
                                                eqt(nv("A"), nv("b"), nv("c2")),
                                                eqt(nv("A"), nv("a"), nv("c2")),
                                            ),
                                        ),
                                        nv("e1"),
                                        nv("c"),
                                        nv("e2"),
                                    ],
                                ),
                            ),
                        ),
                    ),
                ),
            ),
        ),
    );

    // --- List(Nat 要素) ---
    declare(
        &mut env,
        &NIndDecl {
            name: "List".into(),
            sort: 0,
            ctors: vec![
                NCtorDecl {
                    name: "nil".into(),
                    args: vec![],
                },
                NCtorDecl {
                    name: "cons".into(),
                    args: vec![
                        ("h".into(), nconst("Nat")),
                        ("t".into(), nconst("List")),
                    ],
                },
            ],
        },
    )
    .expect("List");

    // head l = List_rec (λ_.Nat) O (λx t ih. x) l
    def(
        &mut env,
        "head",
        npi("l", nconst("List"), nconst("Nat")),
        nlam(
            "l",
            nconst("List"),
            napps(
                nconst("List_rec"),
                vec![
                    nlam("_", nconst("List"), nconst("Nat")),
                    nconst("O"),
                    nlam(
                        "x",
                        nconst("Nat"),
                        nlam("t", nconst("List"), nlam("ih", nconst("Nat"), nv("x"))),
                    ),
                    nv("l"),
                ],
            ),
        ),
    );

    // --- Layer0 命令(スタックマシンモデル) ---
    declare(
        &mut env,
        &NIndDecl {
            name: "Instr".into(),
            sort: 0,
            ctors: vec![
                NCtorDecl {
                    name: "push".into(),
                    args: vec![("n".into(), nconst("Nat"))],
                },
                NCtorDecl {
                    name: "addop".into(),
                    args: vec![],
                },
                NCtorDecl {
                    name: "mulop".into(),
                    args: vec![],
                },
            ],
        },
    )
    .expect("Instr");

    declare(
        &mut env,
        &NIndDecl {
            name: "ICode".into(),
            sort: 0,
            ctors: vec![
                NCtorDecl {
                    name: "inil".into(),
                    args: vec![],
                },
                NCtorDecl {
                    name: "icons".into(),
                    args: vec![
                        ("i".into(), nconst("Instr")),
                        ("r".into(), nconst("ICode")),
                    ],
                },
            ],
        },
    )
    .expect("ICode");

    // iapp c1 c2 = ICode_rec (λ_.ICode→ICode) (λc2.c2) (λi r ih. λc2. icons i (ih c2)) c1
    def(
        &mut env,
        "iapp",
        npi("c1", nconst("ICode"), npi("c2", nconst("ICode"), nconst("ICode"))),
        nlam(
            "c1",
            nconst("ICode"),
            napps(
                nconst("ICode_rec"),
                vec![
                    nlam("_", nconst("ICode"), arr(nconst("ICode"), nconst("ICode"))),
                    nlam("c2", nconst("ICode"), nv("c2")),
                    nlam(
                        "i",
                        nconst("Instr"),
                        nlam(
                            "r",
                            nconst("ICode"),
                            nlam(
                                "ih",
                                arr(nconst("ICode"), nconst("ICode")),
                                nlam(
                                    "c2",
                                    nconst("ICode"),
                                    napps(
                                        nconst("icons"),
                                        vec![nv("i"), napp(nv("ih"), nv("c2"))],
                                    ),
                                ),
                            ),
                        ),
                    ),
                    nv("c1"),
                ],
            ),
        ),
    );

    // exec i s : スタック遷移
    // 二項演算 op の畳み込み:
    //   binfun(op) s = List_rec (λ_.List) nil
    //                    (λb t _. List_rec (λ_.List) (cons b nil)
    //                       (λa t2 _. cons (op a b) t2) t) s
    // (スタック上位を b、その下を a として cons (op a b) を積む)
    let binfun = |op: &str| {
        let op = op.to_string();
        nlam(
            "s",
            nconst("List"),
            napps(
                nconst("List_rec"),
                vec![
                    nlam("_", nconst("List"), nconst("List")),
                    nconst("nil"),
                    nlam(
                        "b",
                        nconst("Nat"),
                        nlam(
                            "t",
                            nconst("List"),
                            nlam(
                                "_",
                                nconst("List"),
                                napps(
                                    nconst("List_rec"),
                                    vec![
                                        nlam("_", nconst("List"), nconst("List")),
                                        napps(nconst("cons"), vec![nv("b"), nconst("nil")]),
                                        nlam(
                                            "a",
                                            nconst("Nat"),
                                            nlam(
                                                "t2",
                                                nconst("List"),
                                                nlam(
                                                    "_",
                                                    nconst("List"),
                                                    napps(
                                                        nconst("cons"),
                                                        vec![
                                                            napps(
                                                                nconst(&op),
                                                                vec![nv("a"), nv("b")],
                                                            ),
                                                            nv("t2"),
                                                        ],
                                                    ),
                                                ),
                                            ),
                                        ),
                                        nv("t"),
                                    ],
                                ),
                            ),
                        ),
                    ),
                    nv("s"),
                ],
            ),
        )
    };
    let addfun = binfun("plus");
    let mulfun = binfun("times");
    def(
        &mut env,
        "exec",
        npi("i", nconst("Instr"), arr(nconst("List"), nconst("List"))),
        nlam(
            "i",
            nconst("Instr"),
            napps(
                nconst("Instr_rec"),
                vec![
                    nlam("_", nconst("Instr"), arr(nconst("List"), nconst("List"))),
                    nlam(
                        "n",
                        nconst("Nat"),
                        nlam("s", nconst("List"), napps(nconst("cons"), vec![nv("n"), nv("s")])),
                    ),
                    addfun,
                    mulfun,
                    nv("i"),
                ],
            ),
        ),
    );

    // run' c s = ICode_rec (λ_.List→List) (λs.s) (λi r ih. λs. ih (exec i s)) c
    def(
        &mut env,
        "run'",
        npi("c", nconst("ICode"), arr(nconst("List"), nconst("List"))),
        nlam(
            "c",
            nconst("ICode"),
            napps(
                nconst("ICode_rec"),
                vec![
                    nlam("_", nconst("ICode"), arr(nconst("List"), nconst("List"))),
                    nlam("s", nconst("List"), nv("s")),
                    nlam(
                        "i",
                        nconst("Instr"),
                        nlam(
                            "r",
                            nconst("ICode"),
                            nlam(
                                "ih",
                                arr(nconst("List"), nconst("List")),
                                nlam(
                                    "s",
                                    nconst("List"),
                                    napp(
                                        nv("ih"),
                                        napps(nconst("exec"), vec![nv("i"), nv("s")]),
                                    ),
                                ),
                            ),
                        ),
                    ),
                    nv("c"),
                ],
            ),
        ),
    );

    // run c = head (run' c nil)
    def(
        &mut env,
        "run",
        npi("c", nconst("ICode"), nconst("Nat")),
        nlam(
            "c",
            nconst("ICode"),
            napp(
                nconst("head"),
                napps(nconst("run'"), vec![nv("c"), nconst("nil")]),
            ),
        ),
    );

    // run'_app c1 c2 s : Eq List (run' (iapp c1 c2) s) (run' c2 (run' c1 s))
    install_run_app(&mut env);

    // small-step 機械(Config/step/codelen/nsteps)と forward simulation の核 sstep_run。
    // S 式で記述し、ローダ経由で型検査・登録する(big-step run' と同値であることを証明)。
    crate::sexp::load_str(&mut env, include_str!("../../lang/smallstep.lang"))
        .expect("small-step machinery must typecheck");

    env
}

/// run'_app の証明(ICode 構造帰納)。
fn install_run_app(env: &mut Env) {
    let runp = |c: NTerm, s: NTerm| napps(nconst("run'"), vec![c, s]);
    let iapp = |a: NTerm, b: NTerm| napps(nconst("iapp"), vec![a, b]);
    let exec = |i: NTerm, s: NTerm| napps(nconst("exec"), vec![i, s]);

    // 動機 MOT = λc1. Π(c2:ICode)(s:List). Eq List (run'(iapp c1 c2) s)(run' c2 (run' c1 s))
    let mot = nlam(
        "c1",
        nconst("ICode"),
        npi(
            "c2",
            nconst("ICode"),
            npi(
                "s",
                nconst("List"),
                eqt(
                    nconst("List"),
                    runp(iapp(nv("c1"), nv("c2")), nv("s")),
                    runp(nv("c2"), runp(nv("c1"), nv("s"))),
                ),
            ),
        ),
    );

    // f_inil = λc2 s. refl List (run' c2 s)
    let f_inil = nlam(
        "c2",
        nconst("ICode"),
        nlam(
            "s",
            nconst("List"),
            napps(nconst("refl"), vec![nconst("List"), runp(nv("c2"), nv("s"))]),
        ),
    );

    // f_icons = λi r ih c2 s. ih c2 (exec i s)
    let mot_r = npi(
        "c2",
        nconst("ICode"),
        npi(
            "s",
            nconst("List"),
            eqt(
                nconst("List"),
                runp(iapp(nv("r"), nv("c2")), nv("s")),
                runp(nv("c2"), runp(nv("r"), nv("s"))),
            ),
        ),
    );
    let f_icons = nlam(
        "i",
        nconst("Instr"),
        nlam(
            "r",
            nconst("ICode"),
            nlam(
                "ih",
                mot_r,
                nlam(
                    "c2",
                    nconst("ICode"),
                    nlam(
                        "s",
                        nconst("List"),
                        napps(nv("ih"), vec![nv("c2"), exec(nv("i"), nv("s"))]),
                    ),
                ),
            ),
        ),
    );

    let ty = npi(
        "c1",
        nconst("ICode"),
        npi(
            "c2",
            nconst("ICode"),
            npi(
                "s",
                nconst("List"),
                eqt(
                    nconst("List"),
                    runp(iapp(nv("c1"), nv("c2")), nv("s")),
                    runp(nv("c2"), runp(nv("c1"), nv("s"))),
                ),
            ),
        ),
    );
    let body = nlam(
        "c1",
        nconst("ICode"),
        napps(
            nconst("ICode_rec"),
            vec![mot, f_inil, f_icons, nv("c1")],
        ),
    );
    def(env, "run'_app", ty, body);
}
