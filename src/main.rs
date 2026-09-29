//! affidavit CLI。
//!
//!   affidavit <lang.spec.af> <lang.impl.af> <program.prog.af>   契約を検査し、(compiler main) を VM で実行
//!   affidavit verify <lang.spec.af> <files...>                  契約を検査して報告(実行しない)
//!
//! 1 つ目のファイルは仕様(構文と意味)で、RISC 機械より前に読み込まれる。

use affidavit::contract::{check_contract, Item};
use affidavit::kernel::env::Env;
use affidavit::kernel::nterm::{napp, nconst};
use affidavit::kernel::reduce::normalize;
use affidavit::meta::loader::load_language;
use affidavit::reflect::reflect_rprog;
use affidavit::reg::{Halt, Vm};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::process::ExitCode;

/// VM の最大ステップ数
const FUEL: u64 = 1_000_000_000;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("help") | Some("--help") | Some("-h") => {
            help();
            ExitCode::SUCCESS
        }
        Some("verify") => verify(&args[1..]),
        _ => run(&args),
    }
}

fn help() {
    println!("affidavit — no program runs until its language has sworn, and been checked.");
    println!();
    println!("  affidavit <lang.spec.af> <lang.impl.af> <program.prog.af>");
    println!("      the first file is the specification (syntax and meaning); it is loaded");
    println!("      before the RISC machine exists. Then the machine, the implementation");
    println!("      (compiler and proofs) and the program. Every definition is type-checked,");
    println!("      the six reserved words are checked, and (compiler main) runs on the machine.");
    println!("      stdin bytes -> input tape, output tape -> stdout (low 8 bits of each word).");
    println!("      e.g. affidavit lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af");
    println!();
    println!("  affidavit verify <lang.spec.af> <files...>");
    println!("      check the files and report each reserved word.");
}

/// 仕様 → 機械 → 実装・プログラムの順にロードする(失敗 = 宣誓がカーネル検査を通らない)。
/// 返り値: 環境、仕様ファイルが定義した名前、ユーザーファイルが定義した名前。
fn load(files: &[String]) -> Result<(Env, HashSet<String>, HashSet<String>), String> {
    let mut srcs = Vec::new();
    for f in files {
        srcs.push(std::fs::read_to_string(f).map_err(|e| format!("read {}: {}", f, e))?);
    }
    let named: Vec<(&str, &str)> = files.iter().map(String::as_str).zip(srcs.iter().map(String::as_str)).collect();
    let Some((spec, rest)) = named.split_first() else {
        return Err("no files given".into());
    };
    let l = load_language(*spec, rest)?;
    Ok((l.env, l.spec_names, l.user_names))
}

fn report(items: &[Item]) {
    let note = |n: &str| match n {
        "main" => "the program, written in your language",
        "spec" => "the meaning of your language (Nat -> Src -> List -> Obs), from the specification file",
        "compiler" => "your syntax -> RProg (the fixed RISC machine)",
        "embed" => "the fixed Minsky machine CP -> your language",
        "satisfaction" => "proof of Sat Src compiler spec _",
        _ => "proof of Complete Src embed spec _",
    };
    for it in items {
        println!("  {} {:<12} {}", if it.ok { "✓" } else { "✗" }, it.name, note(it.name));
        if !it.ok {
            println!("                   {}", it.why);
        }
    }
}

fn run(files: &[String]) -> ExitCode {
    let (env, spec_names, _) = match load(files) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("REJECTED: a sworn statement failed the kernel check. main was not run.");
            eprintln!("{}", e);
            return ExitCode::FAILURE;
        }
    };
    let items = check_contract(&env, &spec_names);
    if items.iter().any(|it| !it.ok) {
        eprintln!("REJECTED: the reserved words are not in order. main was not run.");
        for it in items.iter().filter(|it| !it.ok) {
            eprintln!("  ✗ {}: {}", it.name, it.why);
        }
        return ExitCode::FAILURE;
    }
    // (compiler main) を RProg 値へ正規化し、実機 VM の命令列へ。
    let rprog = normalize(&env, &napp(nconst("compiler"), nconst("main")).lower());
    let machine_code = match reflect_rprog(&env, &rprog) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("REFUSED: {}", e);
            return ExitCode::FAILURE;
        }
    };
    let mut input = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut input);
    let mut vm = Vm::new(input.iter().map(|&b| b as i64).collect());
    let halt = vm.run(&machine_code, FUEL);
    let bytes: Vec<u8> = vm.output.iter().map(|&w| w as u8).collect();
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(&bytes).and_then(|_| stdout.flush());
    match halt {
        Halt::Hlt => ExitCode::SUCCESS,
        Halt::OutOfFuel => {
            eprintln!("(stopped after {} steps without halting; the output so far is a prefix of the sworn output)", FUEL);
            ExitCode::FAILURE
        }
        Halt::Overflow => {
            eprintln!("(stopped: a value would exceed 2^63, outside what this machine can represent; the output so far is a prefix of the sworn output)");
            ExitCode::FAILURE
        }
    }
}

fn verify(files: &[String]) -> ExitCode {
    if files.is_empty() {
        eprintln!("usage: affidavit verify <files...>");
        return ExitCode::FAILURE;
    }
    let (env, spec_names, user_names) = match load(files) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("✗ REJECTED (a sworn statement failed the kernel check): {}", e);
            return ExitCode::FAILURE;
        }
    };
    println!("✓ loaded: the kernel type-checked every definition (every proof in these files is valid)");
    println!("reserved words:");
    let items = check_contract(&env, &spec_names);
    report(&items);
    let ok = items.iter().all(|it| it.ok);
    println!("  -> {}", if ok { "may run" } else { "may NOT run" });
    let mut thms: Vec<&String> = env
        .decls
        .keys()
        .filter(|k| user_names.contains(*k))
        .filter(|k| {
            env.type_of_const(k).is_some_and(|ty| {
                let mut t = ty;
                while let affidavit::kernel::term::Term::Pi(_, _, b) = t {
                    t = (*b).clone();
                }
                matches!(affidavit::kernel::term::spine(&t).0,
                    affidavit::kernel::term::Term::Const(ref c) if c == "Eq")
            })
        })
        .collect();
    thms.sort();
    println!("checked theorems ({}): {}", thms.len(),
        thms.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "));
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
