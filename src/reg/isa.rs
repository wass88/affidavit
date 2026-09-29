//! Layer0 命令セット(DECISIONS D4: RISC 約12命令)。

/// マシンワード。レジスタ値・メモリ値・即値はすべてこの型。
pub type Word = i64;

/// レジスタ番号。無限レジスタ(VM 側で遅延確保)。
pub type Reg = u32;

/// Layer0 命令。`Jz`/`Jmp` の分岐先は命令インデックス(アセンブラがラベルから解決)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instr {
    /// `rd = imm`
    Set(Reg, Word),
    /// `rd = rs`
    Mov(Reg, Reg),
    /// `rd = ra + rb`
    Add(Reg, Reg, Reg),
    /// `rd = ra - rb`
    Sub(Reg, Reg, Reg),
    /// `rd = max(ra - rb, 0)`(自然数の切り捨て減算。カーネルの `RSub` = monus に忠実)
    Monus(Reg, Reg, Reg),
    /// `rd = ra * rb`
    Mul(Reg, Reg, Reg),
    /// `rd = M[ra]`
    Ld(Reg, Reg),
    /// `M[ra] = rb`
    St(Reg, Reg),
    /// `if ra == 0 then pc = addr`
    Jz(Reg, usize),
    /// `pc = addr`
    Jmp(usize),
    /// 入力テープから1語読み `rd` へ(尽きていたら 0)
    In(Reg),
    /// `ra` を出力テープへ
    Out(Reg),
    /// 停止
    Hlt,
}
