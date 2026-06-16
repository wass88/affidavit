//! compiler-proof — レジスタマシンの上に言語・意味論・コンパイラを築き、
//! その健全性を形式的に証明して初めてプログラムを動かせる難解言語。
//!
//! モジュール構成(IMPLEMENTATION.md 参照):
//! - `reg`    : Layer0 レジスタマシン(公理1)            [P0]
//! - `kernel` : CIC 断片の証明カーネル(公理2)           [P1]
//! - `sexp`   : 全レイヤー共通の S 式記法                 [P2]
//! - `meta`   : .lang/.compiler/.proof ローダ            [P2]
//! - `proof`  : ゴール命題生成 + 検証                     [P2]
//! - `driver` : 実行フローの結線                          [P2]
//! - `metacc` : メタコンパイラ ⟦·⟧_meta(CICₛ→Layer0)   [P3-P4]

pub mod reg;
pub mod kernel;
pub mod sexp;
pub mod meta;
pub mod proof;
pub mod driver;
pub mod metacc;
