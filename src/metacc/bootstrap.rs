//! self-host ブートストラップ(P4)。
//!
//! メタコンパイラ自体を **Layer0 命令列** として構成する(`meta_layer0`)。
//! これを Layer0 VM 上で走らせると、入力テープのスタックマシン命令列を読み、
//! ユーザープログラムの RISC 機械語(エンコード列)を出力テープへ吐く。
//! = 「コンパイラがレジスタマシンの上で動く」(方式C)の実機実証。
//!
//! 完全な `eval(meta meta)` の CIC レベル自己適用と形式的正当性は将来枠(BOOTSTRAP.md §2/§4)。
//!
//! エンコーディング:
//!   入力(スタック命令): push n → `0, n` / addop → `1` / 終端 → `2` / mulop → `3`
//!   出力(RISC 命令)   : 4語固定 `op, w1, w2, w3`
//!     op: SET0 MOV1 ADD2 SUB3 MUL4 LD5 ST6 JZ7 JMP8 IN9 OUT10 HLT11

use crate::metacc::repr::StackInstr;
use crate::reg::isa::{Instr, Word};
use std::collections::HashMap;

/// スタック命令列を入力テープ用に符号化(終端 2 付き)。
pub fn encode_stack(code: &[StackInstr]) -> Vec<Word> {
    let mut v = Vec::new();
    for ins in code {
        match ins {
            StackInstr::Push(n) => {
                v.push(0);
                v.push(*n);
            }
            StackInstr::Add => v.push(1),
            StackInstr::Mul => v.push(3),
        }
    }
    v.push(2);
    v
}

/// 出力テープ(4語固定エンコード列)を RISC 命令へ復号。
pub fn decode_risc(words: &[Word]) -> Result<Vec<Instr>, String> {
    if !words.len().is_multiple_of(4) {
        return Err(format!("output length {} not multiple of 4", words.len()));
    }
    let r = |w: Word| w as u32;
    let a = |w: Word| w as usize;
    let mut out = Vec::new();
    for ch in words.chunks(4) {
        let (op, w1, w2, w3) = (ch[0], ch[1], ch[2], ch[3]);
        let ins = match op {
            0 => Instr::Set(r(w1), w2),
            1 => Instr::Mov(r(w1), r(w2)),
            2 => Instr::Add(r(w1), r(w2), r(w3)),
            3 => Instr::Sub(r(w1), r(w2), r(w3)),
            4 => Instr::Mul(r(w1), r(w2), r(w3)),
            5 => Instr::Ld(r(w1), r(w2)),
            6 => Instr::St(r(w1), r(w2)),
            7 => Instr::Jz(r(w1), a(w2)),
            8 => Instr::Jmp(a(w1)),
            9 => Instr::In(r(w1)),
            10 => Instr::Out(r(w1)),
            11 => Instr::Hlt,
            other => return Err(format!("bad opcode {}", other)),
        };
        out.push(ins);
    }
    Ok(out)
}

/// Layer0 命令列を組み立てるための、ラベル後埋めビルダー。
struct B {
    p: Vec<Instr>,
    fixups: Vec<(usize, String)>,
    labels: HashMap<String, usize>,
}
impl B {
    fn new() -> Self {
        B {
            p: Vec::new(),
            fixups: Vec::new(),
            labels: HashMap::new(),
        }
    }
    fn label(&mut self, l: &str) {
        self.labels.insert(l.to_string(), self.p.len());
    }
    fn ins(&mut self, i: Instr) {
        self.p.push(i);
    }
    fn jz(&mut self, r: u32, l: &str) {
        self.fixups.push((self.p.len(), l.to_string()));
        self.p.push(Instr::Jz(r, 0));
    }
    fn jmp(&mut self, l: &str) {
        self.fixups.push((self.p.len(), l.to_string()));
        self.p.push(Instr::Jmp(0));
    }
    /// 定数 1 語を出力テープへ(SET r9,w; OUT r9)。
    fn out_const(&mut self, w: Word) {
        self.ins(Instr::Set(9, w));
        self.ins(Instr::Out(9));
    }
    /// 既にレジスタにある値を1語出力。
    fn out_reg(&mut self, r: u32) {
        self.ins(Instr::Out(r));
    }
    /// 定数 RISC 命令(4語)を出力。
    fn emit4(&mut self, a: Word, b: Word, c: Word, d: Word) {
        self.out_const(a);
        self.out_const(b);
        self.out_const(c);
        self.out_const(d);
    }
    fn finish(mut self) -> Vec<Instr> {
        for (idx, l) in &self.fixups {
            let target = *self.labels.get(l).expect("undefined label");
            match &mut self.p[*idx] {
                Instr::Jz(_, a) => *a = target,
                Instr::Jmp(a) => *a = target,
                _ => unreachable!(),
            }
        }
        self.p
    }
}

/// Layer0 上で動くメタコンパイラ本体。
/// 入力: スタック命令の符号化列。出力: ユーザープログラムの RISC 符号化列。
pub fn meta_layer0() -> Vec<Instr> {
    let mut b = B::new();

    // プレリュード RISC: SET r0,100  = [0,0,100,0]
    b.emit4(0, 0, 100, 0);

    b.label("loop");
    b.ins(Instr::In(10)); // r10 = token
                          // if token == 2 -> finish
    b.ins(Instr::Set(1, 2));
    b.ins(Instr::Sub(2, 10, 1)); // r2 = token - 2
    b.jz(2, "do_finish");
    // if token == 1 -> addop
    b.ins(Instr::Set(1, 1));
    b.ins(Instr::Sub(2, 10, 1));
    b.jz(2, "do_addop");
    // if token == 3 -> mulop
    b.ins(Instr::Set(1, 3));
    b.ins(Instr::Sub(2, 10, 1));
    b.jz(2, "do_mulop");

    // else token == 0 -> push: read n into r11, emit push snippet
    b.ins(Instr::In(11));
    // SET r1,n = [0,1,n,0]  (n は動的: out_reg r11)
    b.out_const(0);
    b.out_const(1);
    b.out_reg(11);
    b.out_const(0);
    // ST r0,r1 = [6,0,1,0]
    b.emit4(6, 0, 1, 0);
    // SET r2,1 = [0,2,1,0]
    b.emit4(0, 2, 1, 0);
    // ADD r0,r0,r2 = [2,0,0,2]
    b.emit4(2, 0, 0, 2);
    b.jmp("loop");

    b.label("do_addop");
    b.emit4(0, 2, 1, 0); // SET r2,1
    b.emit4(3, 0, 0, 2); // SUB r0,r0,r2
    b.emit4(5, 3, 0, 0); // LD r3,r0
    b.emit4(3, 0, 0, 2); // SUB r0,r0,r2
    b.emit4(5, 4, 0, 0); // LD r4,r0
    b.emit4(2, 4, 4, 3); // ADD r4,r4,r3
    b.emit4(6, 0, 4, 0); // ST r0,r4
    b.emit4(2, 0, 0, 2); // ADD r0,r0,r2
    b.jmp("loop");

    b.label("do_mulop"); // do_addop と同型だが ADD→MUL
    b.emit4(0, 2, 1, 0); // SET r2,1
    b.emit4(3, 0, 0, 2); // SUB r0,r0,r2
    b.emit4(5, 3, 0, 0); // LD r3,r0
    b.emit4(3, 0, 0, 2); // SUB r0,r0,r2
    b.emit4(5, 4, 0, 0); // LD r4,r0
    b.emit4(4, 4, 4, 3); // MUL r4,r4,r3
    b.emit4(6, 0, 4, 0); // ST r0,r4
    b.emit4(2, 0, 0, 2); // ADD r0,r0,r2
    b.jmp("loop");

    b.label("do_finish");
    b.emit4(0, 2, 1, 0); // SET r2,1
    b.emit4(3, 0, 0, 2); // SUB r0,r0,r2
    b.emit4(5, 5, 0, 0); // LD r5,r0
    b.emit4(10, 5, 0, 0); // OUT r5
    b.emit4(11, 0, 0, 0); // HLT
    b.ins(Instr::Hlt); // メタコンパイラ自身の停止

    b.finish()
}
