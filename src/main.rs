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
        Some("eval") => run_eval(&args),
        _ => {
            println!("compiler-proof — esolang. See README.md");
            println!("  asm <file> [in...]   run Layer0 assembly");
            println!("  run <prog>           run proven adder via CIC eval   (e.g. run 1+2+3)");
            println!("  native <prog>        run via metacompiler on real Layer0 VM");
            println!("  bootstrap <prog>     run via Layer0-hosted metacompiler (self-host)");
            println!("  load <files..> -- <prog>");
            println!("                       load S-expr sources, verify proof, then run");
            println!("  risc <prog>          run via the in-kernel RISC codegen on the real VM");
            println!("  eval [--risc] <file.lang>... -- <term>");
            println!("                       load language file(s), then normalize <term> and print");
            ExitCode::SUCCESS
        }
    }
}

/// `eval [--risc] <file.lang>... -- <term>`
/// 言語本文(定義+コンパイラ+証明)を読み込み(= カーネル型検査を通る)、与えられた
/// 項を正規化器で評価して結果を表示する。実行はこのバイナリの責務で、言語ファイル側に
/// 反射実行(refl cert)を書く必要はない。基底は prelude(既定)か RISC(--risc)。
fn run_eval(args: &[String]) -> ExitCode {
    use compiler_proof::kernel::reduce::normalize;
    use compiler_proof::kernel::term::{show, spine, Term};

    let rest = &args[2..];
    let risc_base = rest.first().map(String::as_str) == Some("--risc");
    let rest = if risc_base { &rest[1..] } else { rest };
    let Some(sep) = rest.iter().position(|a| a == "--") else {
        eprintln!("usage: compiler-proof eval [--risc] <file.lang>... -- <term>");
        return ExitCode::FAILURE;
    };
    let (files, term_parts) = rest.split_at(sep);
    let term_src = term_parts[1..].join(" ");
    if term_src.is_empty() {
        eprintln!("usage: compiler-proof eval [--risc] <file.lang>... -- <term>");
        return ExitCode::FAILURE;
    }

    // 基底環境(prelude のみ、または RISC 一式)。
    let mut env = if risc_base {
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

    // 言語ファイルを順に読み込む(型検査を通らなければここで失敗 = 証明が不正)。
    for f in files {
        let src = match std::fs::read_to_string(f) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("read {}: {}", f, e);
                return ExitCode::FAILURE;
            }
        };
        if let Err(e) = compiler_proof::sexp::load_str(&mut env, &src) {
            eprintln!("{}: {}", f, e);
            return ExitCode::FAILURE;
        }
    }

    // 項をパースして正規化。
    let forms = match compiler_proof::sexp::parse(&term_src) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("parse term: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let Some(form) = forms.first() else {
        eprintln!("empty term");
        return ExitCode::FAILURE;
    };
    let nterm = match compiler_proof::sexp::read_term(form) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("read term: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let value = normalize(&env, &nterm.lower());

    // 結果を整形: Nat なら数値、List(cons/nil)なら [..]、それ以外は項を表示。
    if let Some(n) = driver::nat_to_u64(&env, &value) {
        println!("{}", n);
        return ExitCode::SUCCESS;
    }
    let mut cur = value.clone();
    let mut items: Vec<u64> = Vec::new();
    let is_list = loop {
        let (head, a) = spine(&cur);
        match &head {
            Term::Const(c) if c == "nil" => break true,
            Term::Const(c) if c == "cons" && a.len() == 2 => match driver::nat_to_u64(&env, &a[0]) {
                Some(x) => {
                    items.push(x);
                    cur = a[1].clone();
                }
                None => break false,
            },
            _ => break false,
        }
    };
    if is_list {
        let body: Vec<String> = items.iter().map(|x| x.to_string()).collect();
        println!("[{}]", body.join(", "));
    } else {
        println!("{}", show(&value));
    }
    ExitCode::SUCCESS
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
