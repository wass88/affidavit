//! メタコンパイラ ⟦·⟧_meta(CICₛ→Layer0)。
//!
//! P3 スコープ: ユーザーコンパイラ ⟦·⟧_user の出力(CIC 上のスタックマシン命令 `ICode`)を
//! 実機 Layer0 RISC 命令へ展開し、P0 VM で実際に走らせる。
//! これで「コンパイラの出力が実機レジスタマシン上で動く」を実証する。
//! 汎用 CICₛ→Layer0 コンパイラと形式的正当性証明は将来枠(BOOTSTRAP §1/§4)。

pub mod bootstrap;
pub mod codegen;
pub mod repr;
pub mod risc_reflect;

pub use bootstrap::{decode_risc, encode_stack, meta_layer0};
pub use codegen::codegen;
pub use repr::{reflect_icode, StackInstr};
pub use risc_reflect::reflect_rprog;
