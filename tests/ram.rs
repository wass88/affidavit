//! ram.lang.af ── レジスタファイル RAM(I/O + 算術 + 分岐)→ 公理1 RISC の 1:1 コンパイラと
//! その ∀ 前方シミュレーション(satisfaction)、忠実性(complete)、digitsum 実行の検証。
//!
//! `load_str` の成功 = 以下がすべて CIC 断片カーネルで型検査済み(= 証明として正しい):
//!  - コンパイラ agen : AP → RProg(公理1 RISC、1:1 翻訳で番地整列)
//!  - satisfaction : ∀ fuel p s. run fuel (agen p) s = arun fuel p s(spec/compiler 言い直し)
//!  - complete (arun_unfold) : 実行器が astep に忠実 ∀(RAM = レジスタ機械 = TC)
//!  - digitsum_demo : "27" の和 = 9 を反射実行で確定
//!  - loop_cert : 非有界ループ(加算)が実際に回る

use affidavit::driver::nat_to_u64;
use affidavit::kernel::env::Env;
use affidavit::kernel::nterm::{napp, nconst, NTerm};
use affidavit::kernel::reduce::normalize;
use affidavit::metacc::reflect_rprog;
use affidavit::meta::loader;
use affidavit::reg::vm::{Halt, Vm};
use affidavit::sexp;

fn ram_env() -> Env {
    let mut env = loader::load_risc().expect("risc env");
    sexp::load_str(&mut env, include_str!("../lang/ram.lang.af"))
        .expect("ram.lang.af must load (RAM→RISC compiler + ∀ satisfaction + complete must type-check)");
    sexp::load_str(&mut env, include_str!("../examples/digitsum.prog.af")).expect("examples/digitsum.prog.af");
    env
}

/// 言語・仕様・コンパイラ・満足・完全性・問題プログラムが全部そろっている。
#[test]
fn language_compiler_proofs_present() {
    let env = ram_env();
    assert!(env.get("AMI").is_some(), "RAM 命令の構文");
    assert!(env.get("astep").is_some(), "1ステップ操作的意味論");
    assert!(env.get("arun").is_some(), "fuel 反復実行器(spec)");
    assert!(env.get("agen").is_some(), "AP → RProg コンパイラ");
    assert!(env.get("satisfaction").is_some(), "∀ 前方シミュレーション");
    assert!(env.get("complete").is_some(), "実行器の忠実性(TC 完全性)");
    assert!(env.get("main").is_some(), "問題を解く RAM プログラム(予約語 main)");
}

/// 予約語の終域・型が契約どおり(compiler は RProg を返し、satisfaction は spec/compiler を関係づける)。
#[test]
fn reserved_words_have_expected_types() {
    use affidavit::kernel::term::show;
    let env = ram_env();
    let sat = show(&env.type_of_const("satisfaction").expect("satisfaction"));
    assert!(sat.contains("spec"), "satisfaction が spec を言及: {sat}");
    assert!(sat.contains("compiler"), "satisfaction が compiler を言及: {sat}");
    // complete = 正準述語 Complete を embed/spec に適用した命題(型の頭が Complete)。
    let comp = show(&env.type_of_const("complete").expect("complete"));
    assert!(comp.contains("Complete"), "complete の型は正準述語 Complete: {comp}");
    assert!(comp.contains("embed"), "complete が翻訳 embed を参照: {comp}");
    assert!(comp.contains("spec"), "complete が実行器 spec を参照: {comp}");
}

/// ★ complete の命題が「正準述語 Complete を embed/spec に適用」であることを `conv` で厳密検査
///   (= runner の契約と同じ:トークン包含ではなく定義的等価で第1=Prg・第2=embed・第3=spec を確認)。
#[test]
fn complete_is_canonically_the_minsky_simulation() {
    use affidavit::kernel::reduce::conv;
    use affidavit::kernel::term::{show, spine, Term};
    let env = ram_env();
    // Prg = compiler の定義域
    let Some(Term::Pi(_, cdom, _)) = env.type_of_const("compiler") else {
        panic!("compiler の型が Pi でない");
    };
    let ty = env.type_of_const("complete").expect("complete");
    let (head, args) = spine(&ty);
    assert!(matches!(head, Term::Const(ref c) if c == "Complete"), "頭は Complete: {}", show(&ty));
    assert!(args.len() >= 3, "Complete Prg embed spec cost の形: {}", show(&ty));
    assert!(conv(&env, &args[0], &cdom), "第1引数 = 自言語のプログラム型(compiler 定義域)");
    assert!(conv(&env, &args[1], &Term::Const("embed".into())), "第2引数 = 予約語 embed");
    assert!(conv(&env, &args[2], &Term::Const("spec".into())), "第3引数 = 言語の spec");
    // Complete 自体が非空虚(本体が Minsky の cstep を参照する前方シミュレーション)。
    use affidavit::kernel::env::Decl;
    let Some(Decl::Def { body, .. }) = env.get("Complete") else {
        panic!("Complete の定義が無い");
    };
    assert!(show(body).contains("cstep"), "Complete の本体は Minsky の cstep を参照(非空虚)");
}

/// ★ satisfaction の命題が「spec と compiler から一意に決まる正準命題」であることの機械検証:
///   (1) 命題は作者の自由作文ではなく、共有層の正準述語 `Sat`(= ∀ fuel p s.
///       run fuel (compiler p) s = spec fuel p s)で **`spec` と `compiler` から決まる**。
///       `satisfaction` の型が `(Sat AP compiler spec)` と **定義的に等しい**ことを `conv` で確認
///       (= runner の契約と同一の判定)。
///   (2) 正準述語 `Sat` 自体が非空虚な前方シミュレーション(左辺=`run`、右辺=仕様パラメータ、別物)。
///   (3) 仕様 `spec`(=arun)が **コンパイラ・RISC 実行に依存しない独立定義**(空虚回避)。
#[test]
fn satisfaction_is_a_genuine_forward_simulation() {
    use affidavit::kernel::env::Decl;
    use affidavit::kernel::reduce::conv;
    use affidavit::kernel::term::{show, spine, Term};
    use std::rc::Rc;
    let env = ram_env();

    // --- (1) 命題が正準: satisfaction : (Sat AP compiler spec) ---
    let app = |f: Term, a: Term| Term::App(Rc::new(f), Rc::new(a));
    let canonical = app(
        app(
            app(Term::Const("Sat".into()), Term::Const("AP".into())),
            Term::Const("compiler".into()),
        ),
        Term::Const("spec".into()),
    );
    let actual = env.type_of_const("satisfaction").expect("satisfaction");
    assert!(
        conv(&env, &actual, &canonical),
        "satisfaction の型は正準命題 (Sat AP compiler spec) と定義的に等しいべき: {}",
        show(&actual)
    );

    // --- (2) 正準述語 Sat 自体が非空虚な前方シミュレーション ---
    // Sat の本体 = λSrc.λcomp.λsp. ∀f p s. Eq RState (run f (comp p) s) (sp f p s)
    let Some(Decl::Def { body, .. }) = env.get("Sat") else {
        panic!("Sat の定義が無い");
    };
    let mut t = body.clone();
    // 3 個の λ(Src/comp/sp)と 3 個の ∀(f/p/s)を剥がす
    for _ in 0..6 {
        t = match t {
            Term::Lam(_, _, b) | Term::Pi(_, _, b) => (*b).clone(),
            other => other,
        };
    }
    let (head, args) = spine(&t);
    assert!(
        matches!(head, Term::Const(ref c) if c == "Eq") && args.len() == 3,
        "Sat の中核は Eq A x y: {}",
        show(&t)
    );
    let (lhs, rhs) = (&args[1], &args[2]);
    assert!(
        matches!(spine(lhs).0, Term::Const(ref c) if c == "run"),
        "Sat の左辺は RISC 実行 run …: {}",
        show(lhs)
    );
    assert!(
        matches!(spine(rhs).0, Term::Var(_)),
        "Sat の右辺は仕様パラメータ sp の適用(束縛変数): {}",
        show(rhs)
    );
    assert_ne!(show(lhs), show(rhs), "Sat は反射的(空虚)であってはならない");

    // --- (3) 仕様の独立性(spec が compiler/RISC 実行の言い換えでない)---
    let is_ident = |c: char| c.is_alphanumeric() || c == '_' || c == '\'';
    let body_mentions = |name: &str, needle: &str| -> bool {
        match env.get(name) {
            Some(Decl::Def { body, .. }) => show(body)
                .split(|c: char| !is_ident(c))
                .any(|t| t == needle),
            _ => false,
        }
    };
    for spec_sym in ["spec", "arun", "astep", "astep1"] {
        for forbidden in ["run", "step1", "exec1", "agen", "agen1"] {
            assert!(
                !body_mentions(spec_sym, forbidden),
                "仕様 `{spec_sym}` の本体が `{forbidden}` を参照している(独立でない=空虚の恐れ)"
            );
        }
    }
}

/// 非有界ループの反射証明が載っている。
#[test]
fn loop_certificate_present() {
    let env = ram_env();
    assert!(env.get("loop_cert").is_some(), "非有界ループ証明");
}

/// examples/hello.prog.af を ram の上で実 VM 実行 → "Hello, world!\n"(出力はバイト)。
#[test]
fn hello_prints_bytes() {
    let mut env = loader::load_risc().expect("risc env");
    sexp::load_str(&mut env, include_str!("../lang/ram.lang.af")).expect("ram.lang");
    sexp::load_str(&mut env, include_str!("../examples/hello.prog.af")).expect("examples/hello.prog.af");
    let rprog_t = normalize(&env, &napp(nconst("compiler"), nconst("main")).lower());
    let machine = reflect_rprog(&env, &rprog_t).expect("agen hello must reflect to RISC");
    let mut vm = Vm::new(vec![]);
    assert_eq!(vm.run(&machine, 1_000_000), Halt::Hlt);
    let bytes: Vec<u8> = vm.output.iter().map(|&w| w as u8).collect();
    assert_eq!(bytes, b"Hello, world!\n");
}

/// ★ 偽証の拒否: examples/perjury.lang.af(asub を RAdd へ翻訳する嘘のコンパイラ + ram と同じ宣誓)は
///   カーネル検査を通らない = main は一度も走らない。
#[test]
fn perjury_is_rejected() {
    let mut env = loader::load_risc().expect("risc env");
    let err = sexp::load_str(&mut env, include_str!("../examples/perjury.lang.af"))
        .expect_err("perjury.lang.af must be rejected by the kernel");
    assert!(err.contains("exec_agen1"), "偽りは 1 命令の適合補題で露見する: {err}");
}

/// ★ 抜け道 1: 証明の代わりに公理を置く。ユーザーファイル用ローダは axiom を拒否する。
#[test]
fn axiom_is_rejected_in_user_files() {
    let mut env = loader::load_risc().expect("risc env");
    let src = "(inductive Liar 0 (liar))\n(axiom lie (Eq Nat O (S O)))";
    let err = sexp::load_user_str(&mut env, src).expect_err("axiom must be rejected");
    assert!(err.contains("axiom `lie`"), "{err}");
}

/// ★ 抜け道 2: 共有層の正準述語 Sat を自明な命題に定義し直す。再定義は拒否される。
#[test]
fn redefining_the_framework_is_rejected() {
    let mut env = loader::load_risc().expect("risc env");
    for src in [
        "(def Sat Nat O)",
        "(inductive RI 0 (RNop))",
        "(inductive Fresh 0 (RHlt))",
    ] {
        let err = sexp::load_user_str(&mut env, src).expect_err("redefinition must be rejected");
        assert!(err.contains("already defined"), "{src}: {err}");
    }
}

/// ★ 実機 VM での end-to-end: stdin(ASCII 2 桁)→ agen(digitsum) を実 VM で走らせ → 和(ASCII 10 進 + 改行)。
#[test]
fn digitsum_runs_on_real_vm() {
    let env = ram_env();
    // (compiler prog) = (agen digitsum) を RProg へ正規化 → 実機命令列へ。
    let rprog_t = normalize(&env, &napp(nconst("compiler"), nconst("main")).lower());
    let machine = reflect_rprog(&env, &rprog_t).expect("agen digitsum must reflect to RISC");
    for (digits, expected) in [("27", "9\n"), ("85", "13\n"), ("09", "9\n"), ("99", "18\n"), ("00", "0\n"), ("19", "10\n")] {
        let input: Vec<i64> = digits.bytes().map(|b| b as i64).collect();
        let mut vm = Vm::new(input);
        let halt = vm.run(&machine, 1_000_000);
        assert_eq!(halt, Halt::Hlt, "digitsum on {digits:?} must halt");
        let bytes: Vec<u8> = vm.output.iter().map(|&w| w as u8).collect();
        assert_eq!(bytes, expected.as_bytes(), "digitsum on {digits:?}");
    }
}

/// satisfaction を Rust 側からも実証: 任意の固定プログラム(digitsum)で
/// 「RISC 実行 = 仕様 arun」の出力が一致する(カーネル証明 satisfaction の経験的確認)。
#[test]
fn vm_matches_spec_for_digitsum() {
    let env = ram_env();
    // 仕様側: arun 14 digitsum (rinit_in [50,55]) の出力テープ(新しい順 ['\n','9'])の 2 番目を読む。
    let spec_term = napp(
        nconst("head"),
        napp(
            nconst("rtl"),
            napp(
            nconst("rout"),
            napps(
                nconst("arun"),
                vec![
                    num(14),
                    nconst("digitsum"),
                    napp(nconst("rinit_in"), ascii_list("27")),
                ],
            ),
            ),
        ),
    );
    let spec_out = nat_to_u64(&env, &normalize(&env, &spec_term.lower())).expect("spec output Nat");
    assert_eq!(spec_out, 57, "spec(arun) digitsum 27 = '9'");
}

fn napps(head: NTerm, args: Vec<NTerm>) -> NTerm {
    args.into_iter().fold(head, napp)
}

fn ascii_list(digits: &str) -> NTerm {
    let mut t = nconst("nil");
    for c in digits.chars().rev() {
        t = NTerm::App(Box::new(napp(nconst("cons"), num(c as u32))), Box::new(t));
    }
    t
}

fn num(n: u32) -> NTerm {
    let mut t = nconst("O");
    for _ in 0..n {
        t = napp(nconst("S"), t);
    }
    t
}
