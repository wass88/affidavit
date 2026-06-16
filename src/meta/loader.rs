//! S 式ファイルからユーザー成果物(言語/コンパイラ/証明)をロードし、
//! 固定ゴール `compiler_correct` に対して検証する高水準 API。
//!
//! 流れ(EXAMPLE-adder / DECISIONS R4):
//!   base_env(標準環境) ── .lang ── .compiler ── .proof ── ゴール検証
//! `.proof` 内の `compiler_correct` がカーネルの型検査を通り、かつ固定ゴール型と
//! 合致して初めて成功する。誤コンパイラ・偽証明はここで弾かれる。

use crate::kernel::env::{Decl, Env};
use crate::meta::base_env;
use crate::proof::{goal, verify};
use crate::sexp;

/// ソース文字列群(.lang/.compiler/.proof の順)を標準環境にロードし、
/// 主定理を固定ゴールに対して検証した環境を返す。
pub fn load_sources(parts: &[&str]) -> Result<Env, String> {
    let mut env = base_env();
    for src in parts {
        sexp::load_str(&mut env, src)?;
    }
    enforce_goal(&env)?;
    Ok(env)
}

/// ファイルパス群を読み、[`load_sources`] と同じ検証を行う。
pub fn load_files(paths: &[std::path::PathBuf]) -> Result<Env, String> {
    let mut srcs = Vec::new();
    for p in paths {
        srcs.push(
            std::fs::read_to_string(p)
                .map_err(|e| format!("read {}: {}", p.display(), e))?,
        );
    }
    let refs: Vec<&str> = srcs.iter().map(String::as_str).collect();
    load_sources(&refs)
}

/// ロード済み環境の `compiler_correct` が固定ゴール型に合致するか検証する。
/// `compiler_correct` が無ければ証明欠如としてエラー。
fn enforce_goal(env: &Env) -> Result<(), String> {
    let proof = match env.get("compiler_correct") {
        Some(Decl::Def { body, .. }) => body.clone(),
        _ => return Err("proof `compiler_correct` is missing".into()),
    };
    let g = goal::compiler_correct().lower();
    verify::verify(env, &proof, &g)
        .map_err(|e| format!("compiler_correct does not match the fixed goal: {}", e))
}

/// リポジトリ同梱の adder ソースを埋め込みで返す(.lang, .compiler, .proof)。
/// `correct=false` のとき誤コンパイラ版を使う。
pub fn adder_sources(correct: bool) -> [&'static str; 3] {
    let lang = include_str!("../../lang/adder.lang");
    let compiler = if correct {
        include_str!("../../lang/adder.compiler")
    } else {
        include_str!("../../lang/adder_bogus.compiler")
    };
    let proof = include_str!("../../lang/adder.proof");
    [lang, compiler, proof]
}

/// 埋め込み adder ソースをロード・検証して環境を返す。
pub fn load_adder(correct: bool) -> Result<Env, String> {
    load_sources(&adder_sources(correct))
}

/// リポジトリ同梱の calc ソース(+ と * を持つ拡張言語)。
pub fn calc_sources() -> [&'static str; 3] {
    [
        include_str!("../../lang/calc.lang"),
        include_str!("../../lang/calc.compiler"),
        include_str!("../../lang/calc.proof"),
    ]
}

/// 埋め込み calc ソースをロード・検証して環境を返す。
pub fn load_calc() -> Result<Env, String> {
    load_sources(&calc_sources())
}

/// calc 環境の上に検証基盤(arith)とカーネル内 RISC マシン(risc)を載せた環境。
/// `risc.lang` 内の `risc_certifies_lit`(カーネルによる RISC 実行検証)もここで型検査される。
pub fn load_risc() -> Result<Env, String> {
    let mut env = load_calc()?;
    crate::sexp::load_str(&mut env, include_str!("../../lang/arith.lang"))
        .map_err(|e| format!("arith.lang: {}", e))?;
    // 自然数比較(≤,<)と frame 補題用の算術梯子。
    crate::sexp::load_str(&mut env, include_str!("../../lang/natcmp.lang"))
        .map_err(|e| format!("natcmp.lang: {}", e))?;
    crate::sexp::load_str(&mut env, include_str!("../../lang/risc.lang"))
        .map_err(|e| format!("risc.lang: {}", e))?;
    // 段1: RISC レベル ∀ forward simulation へ向けた骨格補題(pc 連接 / fuel 加法性)。
    crate::sexp::load_str(&mut env, include_str!("../../lang/risc_lemmas.lang"))
        .map_err(|e| format!("risc_lemmas.lang: {}", e))?;
    // 段2: 構造的実行器 srun と合成補題 srun_app(∀ forward simulation の土台)。
    crate::sexp::load_str(&mut env, include_str!("../../lang/risc_sim.lang"))
        .map_err(|e| format!("risc_sim.lang: {}", e))?;
    // メモリ–スタック不変量 stkmem と frame 補題(∀ forward simulation の心臓部)。
    crate::sexp::load_str(&mut env, include_str!("../../lang/risc_frame.lang"))
        .map_err(|e| format!("risc_frame.lang: {}", e))?;
    // 命令ごと simulation 補題(帰納ステップの中身)。
    crate::sexp::load_str(&mut env, include_str!("../../lang/risc_simlem.lang"))
        .map_err(|e| format!("risc_simlem.lang: {}", e))?;
    // 段3(組み立て): η/結合律/準同型/sp 簿記/Expr 帰納で ∀ forward simulation を完成。
    crate::sexp::load_str(&mut env, include_str!("../../lang/risc_assemble.lang"))
        .map_err(|e| format!("risc_assemble.lang: {}", e))?;
    // 橋渡し: 構造的実行器 srun を絶対 pc+fuel の忠実機械 run へ接続。
    crate::sexp::load_str(&mut env, include_str!("../../lang/risc_bridge.lang"))
        .map_err(|e| format!("risc_bridge.lang: {}", e))?;
    Ok(env)
}
