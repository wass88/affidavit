//! カーネル内 RISC マシン(lang/risc.lang)の `RProg` 値を実機 Layer0 命令列へ reflect する。
//!
//! これにより「CIC の信頼境界内で定義した codegen(`rgen`)の出力」を、実機 P0 VM 上で
//! そのまま実行できる。in-kernel codegen の正当性を、実機レジスタマシンとの一致で検証する
//! 経路(tests/p8_risc.rs)に使う。
//!
//! 注: `rgen` のスタックベースは正規化コストの都合で 2(`lang/risc.lang` 参照)。実機 VM は
//! ベースに依存しないため、ベース 2 の命令列でも結果は同一。

use crate::kernel::env::Env;
use crate::kernel::reduce::normalize;
use crate::kernel::term::{show, spine, Term};
use crate::reg::isa::{Instr, Word};

/// `rgen <icode>` を正規化した `RProg` 値(rnil/rcons の列)を Vec<Instr> へ。
pub fn reflect_rprog(env: &Env, t: &Term) -> Result<Vec<Instr>, String> {
    let mut t = normalize(env, t);
    let mut out = Vec::new();
    loop {
        let (h, args) = spine(&t);
        match &h {
            Term::Const(c) if c == "rnil" => return Ok(out),
            Term::Const(c) if c == "rcons" && args.len() == 2 => {
                out.push(reflect_ri(env, &args[0])?);
                t = normalize(env, &args[1]);
            }
            _ => return Err(format!("not an RProg value: {}", show(&t))),
        }
    }
}

fn nat(env: &Env, t: &Term) -> Result<Word, String> {
    crate::driver::nat_to_u64(env, t)
        .map(|n| n as Word)
        .ok_or_else(|| format!("not a numeral: {}", show(t)))
}

fn reflect_ri(env: &Env, t: &Term) -> Result<Instr, String> {
    let nf = normalize(env, t);
    let (h, a) = spine(&nf);
    let r = |i: usize| -> Result<u32, String> { Ok(nat(env, &a[i])? as u32) };
    let w = |i: usize| -> Result<Word, String> { nat(env, &a[i]) };
    let u = |i: usize| -> Result<usize, String> { Ok(nat(env, &a[i])? as usize) };
    match &h {
        Term::Const(c) if c == "RSet" && a.len() == 2 => Ok(Instr::Set(r(0)?, w(1)?)),
        Term::Const(c) if c == "RMov" && a.len() == 2 => Ok(Instr::Mov(r(0)?, r(1)?)),
        Term::Const(c) if c == "RAdd" && a.len() == 3 => Ok(Instr::Add(r(0)?, r(1)?, r(2)?)),
        // カーネルの RSub は monus(自然数の切り捨て減算)なので VM の Monus へ写す。
        Term::Const(c) if c == "RSub" && a.len() == 3 => Ok(Instr::Monus(r(0)?, r(1)?, r(2)?)),
        Term::Const(c) if c == "RMul" && a.len() == 3 => Ok(Instr::Mul(r(0)?, r(1)?, r(2)?)),
        Term::Const(c) if c == "RLd" && a.len() == 2 => Ok(Instr::Ld(r(0)?, r(1)?)),
        Term::Const(c) if c == "RSt" && a.len() == 2 => Ok(Instr::St(r(0)?, r(1)?)),
        Term::Const(c) if c == "RJz" && a.len() == 2 => Ok(Instr::Jz(r(0)?, u(1)?)),
        Term::Const(c) if c == "RJmp" && a.len() == 1 => Ok(Instr::Jmp(u(0)?)),
        Term::Const(c) if c == "RIn" && a.len() == 1 => Ok(Instr::In(r(0)?)),
        Term::Const(c) if c == "ROut" && a.len() == 1 => Ok(Instr::Out(r(0)?)),
        Term::Const(c) if c == "RHlt" => Ok(Instr::Hlt),
        _ => Err(format!("not an RI value: {}", show(&nf))),
    }
}
