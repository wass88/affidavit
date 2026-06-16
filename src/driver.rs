//! 実行フローの結線(P2, 方式A)。
//! プログラム文字列 → Expr → (検証済みコンパイラを CIC 評価) → 結果 Nat。

use crate::kernel::env::Env;
use crate::kernel::nterm::*;
use crate::kernel::reduce::normalize;
use crate::kernel::term::{spine, Term};
use crate::meta::prelude::nat;

/// "1+2*3" のような具象構文を Expr へパース(`*` が `+` より優先、いずれも左結合)。
/// `+` のみの式は adder/calc 双方で、`*` を含む式は calc(Mul を持つ言語)で動く。
pub fn parse_prog(s: &str) -> Result<NTerm, String> {
    // 加法項を '+' で分割し Add で左結合に畳む。
    let terms: Vec<&str> = s.trim().split('+').collect();
    let mut it = terms.iter();
    let first = it
        .next()
        .ok_or_else(|| "empty program".to_string())?;
    let mut e = parse_term(first)?;
    for t in it {
        e = napps(nconst("Add"), vec![e, parse_term(t)?]);
    }
    Ok(e)
}

/// 乗法項: 因子を '*' で分割し Mul で左結合に畳む。
fn parse_term(s: &str) -> Result<NTerm, String> {
    let factors: Vec<&str> = s.trim().split('*').collect();
    let mut it = factors.iter();
    let first = it.next().ok_or_else(|| "empty term".to_string())?;
    let mut e = parse_factor(first)?;
    for f in it {
        e = napps(nconst("Mul"), vec![e, parse_factor(f)?]);
    }
    Ok(e)
}

/// 因子: 数値リテラル。
fn parse_factor(s: &str) -> Result<NTerm, String> {
    let n: u64 = s
        .trim()
        .parse()
        .map_err(|_| format!("bad number `{}`", s.trim()))?;
    Ok(napp(nconst("Lit"), nat(n)))
}

/// Nat 項(正規形)を整数へ。
pub fn nat_to_u64(env: &Env, t: &Term) -> Option<u64> {
    let mut t = normalize(env, t);
    let mut count = 0u64;
    loop {
        let (h, args) = spine(&t);
        match h {
            Term::Const(c) if c == "O" => return Some(count),
            Term::Const(c) if c == "S" && args.len() == 1 => {
                count += 1;
                t = args[0].clone();
            }
            _ => return None,
        }
    }
}

/// 検証済みコンパイラ経由でプログラムを実行: result = run (compile (parse prog))。
/// (方式A: コンパイラも run も CIC 評価器で走らせる)
pub fn run_program(env: &Env, prog: &str) -> Result<u64, String> {
    let expr = parse_prog(prog)?;
    let t = napp(nconst("run"), napp(nconst("compile"), expr)).lower();
    nat_to_u64(env, &t).ok_or_else(|| "result is not a numeral".to_string())
}

/// プログラムを Expr→compile(CIC 評価)→ICode→スタック命令列まで落とす。
pub fn compile_to_stack(
    env: &Env,
    prog: &str,
) -> Result<Vec<crate::metacc::StackInstr>, String> {
    let expr = parse_prog(prog)?;
    let icode_t = napp(nconst("compile"), expr).lower();
    crate::metacc::reflect_icode(env, &icode_t)
}

/// メタコンパイラ経由で実機 Layer0 VM 上で実行する(P3)。
/// expr → compile(CIC 評価)→ ICode → RISC 展開 → P0 VM 実行 → 出力。
pub fn run_program_native(env: &Env, prog: &str) -> Result<Vec<i64>, String> {
    use crate::metacc::{codegen, reflect_icode};
    use crate::reg::{Halt, Vm};

    let expr = parse_prog(prog)?;
    let icode_t = napp(nconst("compile"), expr).lower();
    let stack = reflect_icode(env, &icode_t)?;
    let machine = codegen(&stack);

    let mut vm = Vm::new(Vec::new());
    match vm.run(&machine, 10_000_000) {
        Halt::Hlt => Ok(vm.output),
        other => Err(format!("machine did not halt cleanly: {:?}", other)),
    }
}
