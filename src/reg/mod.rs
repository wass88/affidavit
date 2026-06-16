//! Layer0: レジスタマシン(公理1)。命令を実行するだけの最小 RISC。

pub mod isa;
pub mod vm;
pub mod asm;

pub use isa::{Instr, Reg, Word};
pub use vm::{Halt, Vm};
