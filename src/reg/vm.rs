//! Layer0 VM。無限レジスタ/メモリ(読み 0 埋め・書き伸長)、fuel 付き実行ループ。
//! TCB の一部: 他モジュールに依存しない純粋な実行器に保つ。

use super::isa::{Instr, Reg, Word};
use std::collections::VecDeque;

/// 実行の終了理由。
#[derive(Debug, PartialEq, Eq)]
pub enum Halt {
    /// `Hlt` 命令で正常停止
    Hlt,
    /// fuel(最大ステップ数)を使い切った
    OutOfFuel,
    /// pc がプログラム範囲外を指した
    BadPc,
    /// 負アドレスへのメモリアクセス
    BadAddr,
}

/// レジスタマシンの状態。
pub struct Vm {
    pub regs: Vec<Word>,
    pub mem: Vec<Word>,
    pub pc: usize,
    pub input: VecDeque<Word>,
    pub output: Vec<Word>,
    pub steps: u64,
}

impl Vm {
    pub fn new(input: Vec<Word>) -> Self {
        Vm {
            regs: Vec::new(),
            mem: Vec::new(),
            pc: 0,
            input: input.into_iter().collect(),
            output: Vec::new(),
            steps: 0,
        }
    }

    #[inline]
    fn rd(&self, r: Reg) -> Word {
        self.regs.get(r as usize).copied().unwrap_or(0)
    }

    #[inline]
    fn wr(&mut self, r: Reg, v: Word) {
        let i = r as usize;
        if i >= self.regs.len() {
            self.regs.resize(i + 1, 0);
        }
        self.regs[i] = v;
    }

    #[inline]
    fn mget(&self, addr: usize) -> Word {
        self.mem.get(addr).copied().unwrap_or(0)
    }

    #[inline]
    fn mset(&mut self, addr: usize, v: Word) {
        if addr >= self.mem.len() {
            self.mem.resize(addr + 1, 0);
        }
        self.mem[addr] = v;
    }

    /// `prog` を最大 `fuel` ステップ実行する。
    pub fn run(&mut self, prog: &[Instr], fuel: u64) -> Halt {
        while self.steps < fuel {
            let instr = match prog.get(self.pc) {
                Some(i) => i.clone(),
                None => return Halt::BadPc,
            };
            self.steps += 1;
            self.pc += 1;
            match instr {
                Instr::Set(d, imm) => self.wr(d, imm),
                Instr::Mov(d, s) => {
                    let v = self.rd(s);
                    self.wr(d, v);
                }
                Instr::Add(d, a, b) => {
                    let v = self.rd(a).wrapping_add(self.rd(b));
                    self.wr(d, v);
                }
                Instr::Sub(d, a, b) => {
                    let v = self.rd(a).wrapping_sub(self.rd(b));
                    self.wr(d, v);
                }
                Instr::Monus(d, a, b) => {
                    let v = self.rd(a).saturating_sub(self.rd(b)).max(0);
                    self.wr(d, v);
                }
                Instr::Mul(d, a, b) => {
                    let v = self.rd(a).wrapping_mul(self.rd(b));
                    self.wr(d, v);
                }
                Instr::Ld(d, a) => {
                    let addr = self.rd(a);
                    if addr < 0 {
                        return Halt::BadAddr;
                    }
                    let v = self.mget(addr as usize);
                    self.wr(d, v);
                }
                Instr::St(a, b) => {
                    let addr = self.rd(a);
                    if addr < 0 {
                        return Halt::BadAddr;
                    }
                    let v = self.rd(b);
                    self.mset(addr as usize, v);
                }
                Instr::Jz(r, addr) => {
                    if self.rd(r) == 0 {
                        self.pc = addr;
                    }
                }
                Instr::Jmp(addr) => self.pc = addr,
                Instr::In(d) => {
                    let v = self.input.pop_front().unwrap_or(0);
                    self.wr(d, v);
                }
                Instr::Out(a) => {
                    let v = self.rd(a);
                    self.output.push(v);
                }
                Instr::Hlt => return Halt::Hlt,
            }
        }
        Halt::OutOfFuel
    }
}
