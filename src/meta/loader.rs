//! 言語の段階的なロード。
//!
//! 仕様(構文と意味)と実装(コンパイラと証明)は別物なので、別の環境で読み込む。
//!
//!   1. prelude(Rust)+ std.lang            … 機械に依存しない道具
//!   2. 仕様ファイル(*.spec.af)             … 構文と意味。RISC 機械はまだ存在しない
//!   3. machine.lang / machine_lemmas.lang / minsky.lang … 固定の機械と正準命題
//!   4. 実装ファイル・プログラムファイル      … コンパイラ、証明、main
//!
//! 仕様は機械より前に読み込まれるので、機械やコンパイラを参照しようがない。
//! 機械層は再定義禁止のローダで読むので、仕様が機械の名前を先取りしていれば読み込みが失敗する。

use crate::kernel::env::Env;
use crate::meta::base_env;
use crate::sexp::{load_str, load_user_str};
use std::collections::HashSet;

/// ロード済みの言語。
pub struct Loaded {
    pub env: Env,
    /// 仕様ファイルが定義した名前(構文と意味)
    pub spec_names: HashSet<String>,
    /// ユーザーファイル(仕様・実装・プログラム)が定義した名前
    pub user_names: HashSet<String>,
}

fn keys(env: &Env) -> HashSet<String> {
    env.decls.keys().cloned().collect()
}

/// 固定の機械層と正準命題を読み込む(再定義禁止)。
fn load_machine(env: &mut Env) -> Result<(), String> {
    for (name, src) in [
        ("machine.lang", include_str!("../../lang/machine.lang")),
        ("machine_lemmas.lang", include_str!("../../lang/machine_lemmas.lang")),
        ("minsky.lang", include_str!("../../lang/minsky.lang")),
    ] {
        load_user_str(env, src).map_err(|e| {
            format!("{}: {} (the specification may not define names the machine uses)", name, e)
        })?;
    }
    Ok(())
}

/// 仕様ファイルと、残りのファイル(実装・プログラム)を段階的に読み込む。
/// 各ファイルは (名前, 内容)。名前はエラー表示に使う。
pub fn load_language(spec: (&str, &str), rest: &[(&str, &str)]) -> Result<Loaded, String> {
    let mut env = base_env();
    load_str(&mut env, include_str!("../../lang/std.lang")).map_err(|e| format!("std.lang: {}", e))?;
    let before = keys(&env);
    load_user_str(&mut env, spec.1).map_err(|e| format!("{}: {}", spec.0, e))?;
    let spec_names: HashSet<String> = keys(&env).difference(&before).cloned().collect();
    load_machine(&mut env)?;
    let before_rest = keys(&env);
    for (name, src) in rest {
        load_user_str(&mut env, src).map_err(|e| format!("{}: {}", name, e))?;
    }
    let mut user_names: HashSet<String> = keys(&env).difference(&before_rest).cloned().collect();
    user_names.extend(spec_names.iter().cloned());
    Ok(Loaded { env, spec_names, user_names })
}
