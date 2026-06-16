//! CIC 上の `ICode` 値(コンパイラ出力)を Rust のスタックマシン命令列へ reflect する。

use crate::driver::nat_to_u64;
use crate::kernel::env::Env;
use crate::kernel::reduce::normalize;
use crate::kernel::term::{spine, Term};

/// 抽象スタックマシン命令(CIC の Instr に対応)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StackInstr {
    Push(i64),
    Add,
    Mul,
}

/// `ICode` 項(正規形)を辿って命令列へ。
pub fn reflect_icode(env: &Env, t: &Term) -> Result<Vec<StackInstr>, String> {
    let mut t = normalize(env, t);
    let mut out = Vec::new();
    loop {
        let (h, args) = spine(&t);
        match &h {
            Term::Const(c) if c == "inil" => return Ok(out),
            Term::Const(c) if c == "icons" && args.len() == 2 => {
                out.push(reflect_instr(env, &args[0])?);
                t = normalize(env, &args[1]);
            }
            _ => return Err(format!("not an ICode value: {}", crate::kernel::term::show(&t))),
        }
    }
}

fn reflect_instr(env: &Env, t: &Term) -> Result<StackInstr, String> {
    let nf = normalize(env, t);
    let (h, args) = spine(&nf);
    match &h {
        Term::Const(c) if c == "push" && args.len() == 1 => {
            let n = nat_to_u64(env, &args[0]).ok_or("push arg not a numeral")?;
            Ok(StackInstr::Push(n as i64))
        }
        Term::Const(c) if c == "addop" => Ok(StackInstr::Add),
        Term::Const(c) if c == "mulop" => Ok(StackInstr::Mul),
        _ => Err(format!("not an Instr value: {}", crate::kernel::term::show(&nf))),
    }
}
