//! スタックマシン命令 → 実機 Layer0 RISC 命令(EXAMPLE-adder §2 の展開)。
//! スタックはメモリ上に実装(sp = r0、先頭 100)。各命令を固定スニペットへ展開。

use crate::metacc::repr::StackInstr;
use crate::reg::isa::Instr;

const SP: u32 = 0; // スタックポインタ
const STACK_BASE: i64 = 100;

/// 命令列を RISC プログラムへ。末尾でスタックトップを出力して停止。
pub fn codegen(code: &[StackInstr]) -> Vec<Instr> {
    let mut out = vec![Instr::Set(SP, STACK_BASE)];
    for ins in code {
        match ins {
            StackInstr::Push(n) => emit_push(&mut out, *n),
            StackInstr::Add => emit_binop(&mut out, false),
            StackInstr::Mul => emit_binop(&mut out, true),
        }
    }
    emit_finish(&mut out);
    out
}

/// push n: M[sp]=n; sp++
fn emit_push(out: &mut Vec<Instr>, n: i64) {
    out.push(Instr::Set(1, n));
    out.push(Instr::St(SP, 1));
    out.push(Instr::Set(2, 1));
    out.push(Instr::Add(SP, SP, 2));
}

/// addop/mulop: pop b, pop a, push (a op b)。op は mul なら *、それ以外 +。
fn emit_binop(out: &mut Vec<Instr>, mul: bool) {
    out.push(Instr::Set(2, 1));
    out.push(Instr::Sub(SP, SP, 2)); // sp--
    out.push(Instr::Ld(3, SP)); // b
    out.push(Instr::Sub(SP, SP, 2)); // sp--
    out.push(Instr::Ld(4, SP)); // a
    out.push(if mul {
        Instr::Mul(4, 4, 3) // a*b
    } else {
        Instr::Add(4, 4, 3) // a+b
    });
    out.push(Instr::St(SP, 4));
    out.push(Instr::Add(SP, SP, 2)); // sp++
}

/// finish: 結果(スタックトップ)を出力して停止
fn emit_finish(out: &mut Vec<Instr>) {
    out.push(Instr::Set(2, 1));
    out.push(Instr::Sub(SP, SP, 2));
    out.push(Instr::Ld(5, SP));
    out.push(Instr::Out(5));
    out.push(Instr::Hlt);
}
