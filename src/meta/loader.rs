//! 枠組みファイル群のロード。
//!
//! 読み込み順: prelude(Rust) → std.lang → machine.lang → machine_lemmas.lang → minsky.lang。
//! machine.lang と machine_lemmas.lang で定義された名前を「機械層」として記録し、
//! 言語の意味(spec)がそれらを参照していないかの検査に使う。

use crate::kernel::env::Env;
use crate::meta::base_env;
use crate::sexp;
use std::collections::HashSet;

/// ロード済みの枠組み。
pub struct Framework {
    pub env: Env,
    /// 機械層(machine.lang / machine_lemmas.lang)が定義した名前
    pub machine_names: HashSet<String>,
}

fn load(env: &mut Env, name: &str, src: &str) -> Result<(), String> {
    sexp::load_str(env, src).map_err(|e| format!("{}: {}", name, e))
}

/// 枠組みをロードする。
pub fn load_framework() -> Result<Framework, String> {
    let mut env = base_env();
    load(&mut env, "std.lang", include_str!("../../lang/std.lang"))?;
    let before: HashSet<String> = env.decls.keys().cloned().collect();
    load(&mut env, "machine.lang", include_str!("../../lang/machine.lang"))?;
    load(&mut env, "machine_lemmas.lang", include_str!("../../lang/machine_lemmas.lang"))?;
    let machine_names = env.decls.keys().filter(|k| !before.contains(*k)).cloned().collect();
    load(&mut env, "minsky.lang", include_str!("../../lang/minsky.lang"))?;
    Ok(Framework { env, machine_names })
}
