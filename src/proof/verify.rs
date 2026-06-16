//! 証明検証: ユーザー証明項をカーネルに投げ、ゴール型に合致するか判定。

use crate::kernel::check::check;
use crate::kernel::env::Env;
use crate::kernel::term::Term;

/// `proof : goal` をカーネルで検査。Ok なら実行を許可してよい。
pub fn verify(env: &Env, proof: &Term, goal: &Term) -> Result<(), String> {
    check(env, &mut Vec::new(), proof, goal)
}
