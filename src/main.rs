//! compiler-proof CLI。
//!   asm <file> [in...]    Layer0 アセンブリを実行(P0)
//!   run <prog>            証明済み adder を CIC 評価で実行(P2, 例: run 1+2+3)
//!   native <prog>         メタコンパイラ経由で実機 Layer0 上で実行(P3)
//!   bootstrap <prog>      Layer0 上のメタコンパイラ自身で機械語化して実行(P4)
//!   load <files..> -- <prog>
//!                         S 式ソース(.lang/.compiler/.proof)を読み、証明検査の上で実行(P5)

use compiler_proof::driver;
use compiler_proof::meta::loader;
use compiler_proof::reg::{asm, Halt, Vm};
use std::process::ExitCode;

/// CLI 既定の検証済み環境。calc(+ と * を持つ adder 上位互換)を S 式ソースから
/// ロードし、固定ゴールの証明を検査した上で返す。`+` のみの式もそのまま動く。
fn proven_env() -> compiler_proof::kernel::env::Env {
    loader::load_calc().expect("calc must verify against the fixed goal")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("asm") => run_asm(&args),
        Some("run") => match args.get(2) {
            Some(prog) => match driver::run_program(&proven_env(), prog) {
                Ok(r) => {
                    println!("{}", r);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    ExitCode::FAILURE
                }
            },
            None => {
                eprintln!("usage: compiler-proof run <prog>   (e.g. run 1+2+3)");
                ExitCode::FAILURE
            }
        },
        Some("native") => run_via(&args, driver::run_program_native),
        Some("bootstrap") => run_bootstrap(&args),
        Some("load") => run_load(&args),
        Some("risc") => run_risc(&args),
        // 既定動作 = eval(言語本文を読み込み、項を評価して実行)。`eval` キーワードは任意。
        Some("eval") => run_eval(&args[2..]),
        // 検証モード: 言語をロード(=全 def を型検査)し、含まれる正当性/完全性の定理を列挙。
        Some("verify") => run_verify(&args[2..]),
        None | Some("help") | Some("--help") | Some("-h") => {
            println!("compiler-proof — esolang. 既定動作: 言語の main を stdin に適用し stdout へ。");
            println!();
            println!("実行(既定):");
            println!("  [--prelude] <file.lang>...        言語を読み込み (main <stdin>) を実行");
            println!("    言語は main : List Nat -> (List Nat | Nat) を定義する(入出力=バイト列)");
            println!("    例: printf '34' | cargo run -- lang/digitsum.lang        # => 7");
            println!();
            println!("検証モード(オプション):");
            println!("  verify [--prelude] <file.lang>... 言語をロード(=全 def 型検査)し、");
            println!("                                    含まれる正当性/完全性の定理(Eq 型)を列挙");
            println!("  load <files..> -- <prog>          固定ゴールの証明検査つきで実行");
            println!("  run <prog> / native / bootstrap / risc / asm <file>");
            ExitCode::SUCCESS
        }
        // それ以外は eval として扱う(ファイル列 + -- <term>)。
        _ => run_eval(&args[1..]),
    }
}

/// 既定動作: `[--prelude] <file.lang>...`
/// 言語本文(定義+コンパイラ+証明)を読み込み(= カーネル型検査を通る)、その言語が定義した
/// `main : List Nat → (List Nat | Nat)` を **stdin** に適用して正規化し、結果を **stdout** に出す。
/// 実行経路は `(main <stdin>)` 固定。任意項は受け付けない(言語バイパスのズルを封じる)。
/// 入出力は List Nat(各要素=バイト)。出力が Nat なら 10 進、List なら生バイトで書く。
/// 基底は RISC 一式が既定。`--prelude` で prelude のみに切替(自動フォールバックはしない)。
fn run_eval(rest: &[String]) -> ExitCode {
    use compiler_proof::kernel::env::Env;
    use compiler_proof::kernel::nterm::{napp, nconst, NTerm};
    use compiler_proof::kernel::reduce::normalize;
    use compiler_proof::kernel::term::{show, spine, Term};
    use std::io::{Read, Write};

    let (use_risc, files) = match rest.first().map(String::as_str) {
        Some("--prelude") => (false, &rest[1..]),
        Some("--risc") => (true, &rest[1..]),
        _ => (true, rest),
    };
    if files.is_empty() {
        eprintln!("usage: compiler-proof [--prelude] <file.lang>...   (stdin → main → stdout)");
        return ExitCode::FAILURE;
    }

    // 言語ファイルを読み込み(型検査を通らなければ失敗 = 証明が不正)。再定義は許さない方針だが
    // ここでは基底+ファイルを順にロードするだけ(衝突はローダ側の責務)。
    let mut srcs: Vec<String> = Vec::new();
    for f in files {
        match std::fs::read_to_string(f) {
            Ok(s) => srcs.push(s),
            Err(e) => {
                eprintln!("read {}: {}", f, e);
                return ExitCode::FAILURE;
            }
        }
    }
    let build = |use_risc: bool| -> Result<Env, String> {
        let mut env = if use_risc {
            loader::load_risc()?
        } else {
            compiler_proof::meta::prelude::base_env()
        };
        for s in &srcs {
            compiler_proof::sexp::load_str(&mut env, s)?;
        }
        Ok(env)
    };
    let env = match build(use_risc) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::FAILURE;
        }
    };
    // run の要件: 予約語の契約(main/spec/correct/complete)をすべて満たすこと。
    let status = contract_status(&env);
    let missing: Vec<&str> = status.iter().filter(|(_, ok)| !ok).map(|(n, _)| *n).collect();
    if !missing.is_empty() {
        eprintln!("error: run の要件を満たしていません(予約語が不足/不正): {}", missing.join(", "));
        eprintln!("  必要: main(エントリ) / spec(仕様) / correct(=spec を実装, Eq 型) / complete(cm 還元, Eq 型)");
        eprintln!("  `verify` で詳細を確認できます。");
        return ExitCode::FAILURE;
    }

    // stdin を生バイトで読み、List Nat(各要素=バイト値)へ。
    let mut input_bytes: Vec<u8> = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut input_bytes);
    let nat = |n: u8| -> NTerm {
        let mut t = nconst("O");
        for _ in 0..n {
            t = napp(nconst("S"), t);
        }
        t
    };
    let mut inp = nconst("nil");
    for &b in input_bytes.iter().rev() {
        inp = napp(napp(nconst("cons"), nat(b)), inp);
    }

    // 実行経路は固定: (main <stdin>) を正規化する。
    let term = napp(nconst("main"), inp);
    let value = normalize(&env, &term.lower());

    // 出力: Nat なら 10 進+改行、List Nat なら生バイト、それ以外は項を表示。
    if let Some(n) = driver::nat_to_u64(&env, &value) {
        println!("{}", n);
        return ExitCode::SUCCESS;
    }
    let mut cur = value.clone();
    let mut out: Vec<u8> = Vec::new();
    let is_list = loop {
        let (head, a) = spine(&cur);
        match &head {
            Term::Const(c) if c == "nil" => break true,
            Term::Const(c) if c == "cons" && a.len() == 2 => match driver::nat_to_u64(&env, &a[0]) {
                Some(x) => {
                    out.push((x & 0xff) as u8);
                    cur = a[1].clone();
                }
                None => break false,
            },
            _ => break false,
        }
    };
    if is_list {
        let _ = std::io::stdout().write_all(&out);
    } else {
        println!("{}", show(&value));
    }
    ExitCode::SUCCESS
}

/// 検証モード: `verify [--prelude] <file.lang>...`
/// 言語をロードする = カーネルが**全 def を型検査**する(= 含まれる証明はすべて検証済み)。
/// その上で、ユーザーが定義した `Eq` 型の def(= 正当性 `*_correct`/完全性 `*_fwd_sim` 等の
/// 定理)を列挙する。ロードに失敗すれば証明が不正 = 検証失敗。実行(main)はしない。
fn run_verify(rest: &[String]) -> ExitCode {
    use compiler_proof::kernel::term::{show, spine, Term};
    use std::collections::HashSet;

    let (use_risc, files) = match rest.first().map(String::as_str) {
        Some("--prelude") => (false, &rest[1..]),
        Some("--risc") => (true, &rest[1..]),
        _ => (true, rest),
    };
    if files.is_empty() {
        eprintln!("usage: compiler-proof verify [--prelude] <file.lang>...");
        return ExitCode::FAILURE;
    }

    let mut env = if use_risc {
        match loader::load_risc() {
            Ok(e) => e,
            Err(e) => {
                eprintln!("load risc base: {}", e);
                return ExitCode::FAILURE;
            }
        }
    } else {
        compiler_proof::meta::prelude::base_env()
    };
    // 基底のシンボルを記録(ユーザー定義の定理だけを抽出するため)。
    let base_keys: HashSet<String> = env.decls.keys().cloned().collect();

    for f in files {
        let src = match std::fs::read_to_string(f) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("read {}: {}", f, e);
                return ExitCode::FAILURE;
            }
        };
        if let Err(e) = compiler_proof::sexp::load_str(&mut env, &src) {
            eprintln!("✗ 検証失敗(型検査を通らない = 証明が不正): {}: {}", f, e);
            return ExitCode::FAILURE;
        }
    }

    // ユーザー定義のうち型が `Eq …`(∀ も剥がす)の def を定理として収集。
    let mut thms: Vec<(String, String)> = Vec::new();
    for name in env.decls.keys() {
        if base_keys.contains(name) {
            continue;
        }
        let Some(ty) = env.type_of_const(name) else { continue };
        let mut t = ty.clone();
        loop {
            let next = if let Term::Pi(_, _, body) = &t {
                Some((**body).clone())
            } else {
                None
            };
            match next {
                Some(b) => t = b,
                None => break,
            }
        }
        if matches!(spine(&t).0, Term::Const(ref c) if c == "Eq") {
            thms.push((name.clone(), show(&ty)));
        }
    }
    thms.sort();

    println!("✓ ロード成功 = カーネルが全 def を型検査(含まれる証明はすべて検証済み)");
    // run の要件(予約語の契約)。
    let status = contract_status(&env);
    println!("run 要件(予約語の契約):");
    for (name, ok) in &status {
        let mark = if *ok { "✓" } else { "✗" };
        let note = match *name {
            "main" => "エントリ List Nat → 出力",
            "spec" => "陽な仕様(言語の意味)",
            "correct" => "コンパイラ正当性(Eq 型・spec を実装)",
            _ => "完全性(Eq 型・cm 還元)",
        };
        println!("  {} {:<8} {}", mark, name, note);
    }
    let runnable = status.iter().all(|(_, ok)| *ok);
    println!("  → run {}", if runnable { "可能" } else { "不可(要件不足)" });
    // 参考: 検証済みの Eq 型定理一覧。
    println!("検証済みの定理({} 件): {}", thms.len(),
        thms.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>().join(", "));
    if runnable { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// 予約語の契約。run できる要件 = これら4つがすべて満たされること。
///   main     : エントリ(List Nat → 出力)。
///   spec     : 陽な仕様(言語の意味)。
///   correct  : コンパイラ正当性(Eq 型で `spec` を参照。問題ではなく「仕様を正しく実装」)。
///   complete : 完全性(Eq 型で `cm` の実行 `crun`/`cstep` を参照 = cm からの還元)。
fn contract_status(env: &compiler_proof::kernel::env::Env) -> [(&'static str, bool); 4] {
    [
        ("main", env.get("main").is_some()),
        ("spec", env.get("spec").is_some()),
        ("correct", eq_thm_mentions(env, "correct", &["spec"])),
        ("complete", eq_thm_mentions(env, "complete", &["crun", "cstep", "cm"])),
    ]
}

/// `name` が「∀ を剥がすと頭が Eq の定理」で、その型が needles のいずれかをトークンとして含むか。
fn eq_thm_mentions(
    env: &compiler_proof::kernel::env::Env,
    name: &str,
    needles: &[&str],
) -> bool {
    use compiler_proof::kernel::term::{show, spine, Term};
    let Some(ty) = env.type_of_const(name) else {
        return false;
    };
    let mut t = ty.clone();
    loop {
        let next = if let Term::Pi(_, _, body) = &t {
            Some((**body).clone())
        } else {
            None
        };
        match next {
            Some(b) => t = b,
            None => break,
        }
    }
    if !matches!(spine(&t).0, Term::Const(ref c) if c == "Eq") {
        return false;
    }
    let s = show(&ty);
    let is_ident = |c: char| c.is_alphanumeric() || c == '_' || c == '\'';
    needles
        .iter()
        .any(|n| s.split(|c: char| !is_ident(c)).any(|tok| tok == *n))
}

fn run_asm(args: &[String]) -> ExitCode {
    let Some(path) = args.get(2) else {
        eprintln!("usage: compiler-proof asm <file.s> [input ...]");
        return ExitCode::FAILURE;
    };
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {}: {}", path, e);
            return ExitCode::FAILURE;
        }
    };
    let prog = match asm::assemble(&src) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("assemble error: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let input: Vec<i64> = args[3..].iter().filter_map(|s| s.parse().ok()).collect();
    let mut vm = Vm::new(input);
    println!("halt: {:?}", vm.run(&prog, 10_000_000));
    println!("output: {:?}", vm.output);
    ExitCode::SUCCESS
}

fn run_via(
    args: &[String],
    f: fn(&compiler_proof::kernel::env::Env, &str) -> Result<Vec<i64>, String>,
) -> ExitCode {
    let Some(prog) = args.get(2) else {
        eprintln!("usage: compiler-proof native <prog>");
        return ExitCode::FAILURE;
    };
    match f(&proven_env(), prog) {
        Ok(out) => {
            println!("{:?}", out);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {}", e);
            ExitCode::FAILURE
        }
    }
}

/// `load f1 f2 ... -- <prog>`: S 式ソースを読み、固定ゴールの証明検査を経て実行。
fn run_load(args: &[String]) -> ExitCode {
    let rest = &args[2..];
    let Some(sep) = rest.iter().position(|a| a == "--") else {
        eprintln!("usage: compiler-proof load <files..> -- <prog>");
        return ExitCode::FAILURE;
    };
    let files: Vec<std::path::PathBuf> = rest[..sep].iter().map(Into::into).collect();
    let Some(prog) = rest.get(sep + 1) else {
        eprintln!("usage: compiler-proof load <files..> -- <prog>");
        return ExitCode::FAILURE;
    };
    if files.is_empty() {
        eprintln!("load: no source files given");
        return ExitCode::FAILURE;
    }
    let env = match loader::load_files(&files) {
        Ok(env) => {
            eprintln!("proof OK: compiler_correct verified against the fixed goal");
            env
        }
        Err(e) => {
            eprintln!("rejected: {}", e);
            return ExitCode::FAILURE;
        }
    };
    match driver::run_program(&env, prog) {
        Ok(r) => {
            println!("{}", r);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {}", e);
            ExitCode::FAILURE
        }
    }
}

/// `risc <prog>`: カーネル内で定義した codegen(`rgen`)の出力を実機 P0 VM で実行。
fn run_risc(args: &[String]) -> ExitCode {
    use compiler_proof::kernel::nterm::{napp, nconst, NTerm};
    use compiler_proof::metacc::reflect_rprog;
    let Some(prog) = args.get(2) else {
        eprintln!("usage: compiler-proof risc <prog>");
        return ExitCode::FAILURE;
    };
    let env = match loader::load_risc() {
        Ok(env) => env,
        Err(e) => {
            eprintln!("load risc model: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let e = match driver::parse_prog(prog) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("parse: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let rprog_t = NTerm::lower(&napp(nconst("rgen"), napp(nconst("compile"), e)));
    let machine = match reflect_rprog(&env, &rprog_t) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("reflect rgen: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let mut vm = Vm::new(Vec::new());
    vm.run(&machine, 10_000_000);
    println!("{:?}", vm.output);
    ExitCode::SUCCESS
}

fn run_bootstrap(args: &[String]) -> ExitCode {
    use compiler_proof::metacc;
    let Some(prog) = args.get(2) else {
        eprintln!("usage: compiler-proof bootstrap <prog>");
        return ExitCode::FAILURE;
    };
    let env = proven_env();
    let stack = match driver::compile_to_stack(&env, prog) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {}", e);
            return ExitCode::FAILURE;
        }
    };
    // Layer0 上のメタコンパイラで機械語化。
    let meta = metacc::meta_layer0();
    let mut vm = Vm::new(metacc::encode_stack(&stack));
    if vm.run(&meta, 10_000_000) != Halt::Hlt {
        eprintln!("metacompiler did not halt");
        return ExitCode::FAILURE;
    }
    let machine = match metacc::decode_risc(&vm.output) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("decode error: {}", e);
            return ExitCode::FAILURE;
        }
    };
    // 生成された機械語を実行。
    let mut vm2 = Vm::new(Vec::new());
    vm2.run(&machine, 10_000_000);
    println!("{:?}", vm2.output);
    ExitCode::SUCCESS
}
