//! P2 DoD: 「証明しないと動かない」esolang が成立する。
//! adder 言語を 4 層貫き、コンパイラ正当性の証明がカーネルを通って初めて実行できる。

use compiler_proof::driver;
use compiler_proof::kernel::check::check;
use compiler_proof::kernel::env::{Decl, Env};
use compiler_proof::kernel::inductive::declare;
use compiler_proof::kernel::nterm::NTerm;
use compiler_proof::meta::{adder, base_env};
use compiler_proof::proof::{goal, verify::verify};

fn try_def(env: &mut Env, name: &str, ty: NTerm, body: NTerm) -> Result<(), String> {
    let tyt = ty.lower();
    let bt = body.lower();
    check(env, &mut Vec::new(), &bt, &tyt)?;
    env.insert(name, Decl::Def { ty: tyt, body: bt });
    Ok(())
}

/// 言語(Expr/eval/compile)を登録し、証明を検証する。証明が通れば実行可能な env を返す。
fn setup(correct_compiler: bool) -> Result<Env, String> {
    let mut env = base_env();
    declare(&mut env, &adder::expr_decl()).unwrap();

    let (ety, eb) = adder::eval_def();
    try_def(&mut env, "eval", ety, eb).unwrap();

    let (cty, cb) = if correct_compiler {
        adder::compile_def()
    } else {
        adder::compile_def_bogus()
    };
    try_def(&mut env, "compile", cty, cb).unwrap();

    // --- proof: 補題 L0 を型検査して登録 ---
    let (l0t, l0b) = adder::l0_def();
    try_def(&mut env, "L0", l0t, l0b)?; // 誤コンパイラではここで失敗する

    // --- proof: 主定理を固定ゴールに対して検証 ---
    let (_ct, cbody) = adder::correct_def();
    verify(&env, &cbody.lower(), &goal::compiler_correct().lower())?;

    Ok(env)
}

#[test]
fn proven_adder_runs() {
    let env = setup(true).expect("correct compiler must be provable");
    assert_eq!(driver::run_program(&env, "1+2+3").unwrap(), 6);
    assert_eq!(driver::run_program(&env, "2+2").unwrap(), 4);
    assert_eq!(driver::run_program(&env, "0").unwrap(), 0);
    assert_eq!(driver::run_program(&env, "9+9+9+9").unwrap(), 36);
    assert_eq!(driver::run_program(&env, "7").unwrap(), 7);
}

#[test]
fn bogus_compiler_is_rejected() {
    // 誤ったコンパイラでは正当性証明が通らない → 実行を許可できない。
    let r = setup(false);
    assert!(
        r.is_err(),
        "a wrong compiler must fail to prove correctness, but setup succeeded"
    );
}

#[test]
fn missing_proof_is_rejected() {
    // 「証明なし」を模す: 自明な誤った証明項はゴールに対して落ちる。
    let mut env = base_env();
    declare(&mut env, &adder::expr_decl()).unwrap();
    let (ety, eb) = adder::eval_def();
    try_def(&mut env, "eval", ety, eb).unwrap();
    let (cty, cb) = adder::compile_def();
    try_def(&mut env, "compile", cty, cb).unwrap();

    // ふざけた証明: λe. (refl Nat (eval e)) は run(compile e)=eval e を示せない。
    use compiler_proof::kernel::nterm::*;
    let bogus = nlam(
        "e",
        nconst("Expr"),
        napps(nconst("refl"), vec![nconst("Nat"), napp(nconst("eval"), nv("e"))]),
    );
    let r = verify(&env, &bogus.lower(), &goal::compiler_correct().lower());
    assert!(r.is_err(), "bogus proof must be rejected");
}
