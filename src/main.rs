//! affidavit CLI。
//!   asm <file> [in...]    Layer0 アセンブリを実行(P0)
//!   run <prog>            証明済み adder を CIC 評価で実行(P2, 例: run 1+2+3)
//!   native <prog>         メタコンパイラ経由で実機 Layer0 上で実行(P3)
//!   bootstrap <prog>      Layer0 上のメタコンパイラ自身で機械語化して実行(P4)
//!   load <files..> -- <prog>
//!                         S 式ソース(.lang/.compiler/.proof)を読み、証明検査の上で実行(P5)

use affidavit::driver;
use affidavit::meta::loader;
use affidavit::reg::{asm, Halt, Vm};
use std::process::ExitCode;

/// CLI 既定の検証済み環境。calc(+ と * を持つ adder 上位互換)を S 式ソースから
/// ロードし、固定ゴールの証明を検査した上で返す。`+` のみの式もそのまま動く。
fn proven_env() -> affidavit::kernel::env::Env {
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
                eprintln!("usage: affidavit run <prog>   (e.g. run 1+2+3)");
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
            println!("affidavit — no program runs until its language has sworn, and been checked.");
            println!();
            println!("run:");
            println!("  <language.lang.af> <program.prog.af>    type-check every definition, then run (compiler main) on the RISC VM");
            println!("    required: main / spec / compiler (into RProg) / embed / satisfaction / complete");
            println!("    stdin bytes -> input tape; output tape -> stdout bytes");
            println!("    e.g. printf 27 | affidavit lang/ram.lang.af examples/digitsum.prog.af   # 9");
            println!();
            println!("inspect:");
            println!("  verify <file.lang>...             check the files and report each reserved word");
            println!();
            println!("legacy (earlier stages of the project):");
            println!("  load <files..> -- <prog> / run <prog> / native / bootstrap / risc / asm <file>");
            ExitCode::SUCCESS
        }
        // それ以外は eval として扱う(ファイル列 + -- <term>)。
        _ => run_eval(&args[1..]),
    }
}

/// 既定動作: `[--prelude] <file.lang>...`
/// 言語本文(定義+コンパイラ+証明)を読み込み(= カーネル型検査=証明検査)、`(compiler prog)`
/// を正規化して **固定ターゲット RProg(公理1 の RISC)** のコードを取り出し、**実機 RISC VM** で
/// 実行する。実行はカーネル正規化(reflective)ではなく実機 VM。コンパイル先は言語ファイルが
/// 定義できない(システムが RProg に固定)。stdin→入力(RIn)、出力=ROut。
/// 基底は RISC 一式が既定。`--prelude` で prelude のみに切替(自動フォールバックはしない)。
fn run_eval(rest: &[String]) -> ExitCode {
    use affidavit::kernel::env::Env;
    use affidavit::kernel::nterm::{napp, nconst};
    use affidavit::kernel::reduce::normalize;
    use affidavit::metacc::reflect_rprog;
    use std::io::{Read, Write};

    let (use_risc, files) = match rest.first().map(String::as_str) {
        Some("--prelude") => (false, &rest[1..]),
        Some("--risc") => (true, &rest[1..]),
        _ => (true, rest),
    };
    if files.is_empty() {
        eprintln!("usage: affidavit [--prelude] <file.lang>...   (stdin → main → stdout)");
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
            affidavit::meta::prelude::base_env()
        };
        for s in &srcs {
            affidavit::sexp::load_user_str(&mut env, s)?;
        }
        Ok(env)
    };
    let env = match build(use_risc) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("REJECTED: a sworn statement failed the kernel check. main was not run.");
            eprintln!("{}", e);
            return ExitCode::FAILURE;
        }
    };
    // run の要件: 予約語の契約(main/spec/compiler/embed/satisfaction/complete)をすべて満たすこと。
    let status = contract_status(&env);
    let missing: Vec<&str> = status.iter().filter(|(_, ok)| !ok).map(|(n, _)| *n).collect();
    if !missing.is_empty() {
        eprintln!("REJECTED: missing or ill-typed reserved words: {}. main was not run.", missing.join(", "));
        eprintln!("  required: main / spec / compiler (into RProg) / embed / satisfaction / complete");
        eprintln!("  `affidavit verify <files>` shows the details.");
        return ExitCode::FAILURE;
    }

    // コンパイル: (compiler prog) を正規化して RISC プログラム RProg を得る(= コード本体だけ。
    // 実行トレースではないので軽い)。これを実機 RISC VM(公理1)に反映して走らせる。
    // 実行そのものはカーネル正規化(reflective)ではなく実機 VM が行う。
    let rprog = normalize(&env, &napp(nconst("compiler"), nconst("main")).lower());
    let machine = match reflect_rprog(&env, &rprog) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("reflect compiler output: {}", e);
            return ExitCode::FAILURE;
        }
    };

    // I/O は RIn/ROut。stdin の各バイトを VM の入力(RIn が読む)に載せ、ROut の各語を 1 バイトで出す。
    let mut input_bytes: Vec<u8> = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut input_bytes);
    let words: Vec<i64> = input_bytes.iter().map(|&b| b as i64).collect();
    let mut vm = Vm::new(words);
    vm.run(&machine, 100_000_000);
    // 出力テープの各語を 1 バイトとして stdout へ(入力と対称。256 以上は下位 8 ビット)。
    let bytes: Vec<u8> = vm.output.iter().map(|&w| w as u8).collect();
    let mut stdout = std::io::stdout().lock();
    if stdout.write_all(&bytes).and_then(|_| stdout.flush()).is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// 検証モード: `verify [--prelude] <file.lang>...`
/// 言語をロードする = カーネルが**全 def を型検査**する(= 含まれる証明はすべて検証済み)。
/// その上で、ユーザーが定義した `Eq` 型の def(= 正当性 `*_correct`/完全性 `*_fwd_sim` 等の
/// 定理)を列挙する。ロードに失敗すれば証明が不正 = 検証失敗。実行(main)はしない。
fn run_verify(rest: &[String]) -> ExitCode {
    use affidavit::kernel::term::{show, spine, Term};
    use std::collections::HashSet;

    let (use_risc, files) = match rest.first().map(String::as_str) {
        Some("--prelude") => (false, &rest[1..]),
        Some("--risc") => (true, &rest[1..]),
        _ => (true, rest),
    };
    if files.is_empty() {
        eprintln!("usage: affidavit verify [--prelude] <file.lang>...");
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
        affidavit::meta::prelude::base_env()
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
        if let Err(e) = affidavit::sexp::load_user_str(&mut env, &src) {
            eprintln!("✗ REJECTED (a sworn statement failed the kernel check): {}: {}", f, e);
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

    println!("✓ loaded: the kernel type-checked every definition (every proof in these files is valid)");
    // run の要件(予約語の契約)。
    let status = contract_status(&env);
    println!("reserved words:");
    for (name, ok) in &status {
        let mark = if *ok { "✓" } else { "✗" };
        let note = match *name {
            "main" => "the program, written in your language",
            "spec" => "the meaning of your language",
            "compiler" => "your syntax -> RProg (the fixed RISC machine)",
            "embed" => "the fixed Minsky machine CP -> your language",
            "satisfaction" => "proof of Sat _ compiler spec (compiled RISC run = spec)",
            _ => "proof of Complete _ embed spec (every Minsky step is reproduced)",
        };
        println!("  {} {:<12} {}", mark, name, note);
    }
    let runnable = status.iter().all(|(_, ok)| *ok);
    println!("  -> {}", if runnable { "may run" } else { "may NOT run (missing or ill-typed reserved words)" });
    // 参考: 検証済みの Eq 型定理一覧。
    println!("checked theorems ({}): {}", thms.len(),
        thms.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>().join(", "));
    if runnable { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// 予約語の契約。run できる要件 = これら5つがすべて満たされること。
///   prog     : 言語で書いたプログラム(AST)。実行 = (compiler prog) を固定 RISC で走らせる。
///   spec     : 陽な仕様(言語の意味)。
///   compiler : コンパイラ。**終域は固定ターゲット `RProg`(公理1 の RISC)**。言語が自前の
///              ターゲットを定義することは許さない(コンパイル先はシステムが固定する)。
///   satisfaction : 正準命題 `Sat Src compiler spec`(= ∀ fuel p s. run fuel (compiler p) s = spec …)
///                  の証明。命題は spec/compiler から一意に決まり(作者は書かない)、型が正準形と
///                  定義的に等しいことを `conv` で検査する(空虚・捏造を排除)。
///   embed    : 翻訳機。**フレームワーク固定の基準 TC モデル(2カウンタ Minsky 機械 `CP`)**を
///              自言語のプログラムへ写す関数(型 `CP → <compiler の定義域>`)。TC 基準は作者が
///              偽造できないよう共有層 `risc.lang` に固定し、その翻訳だけを作者が与える。
///   complete : 完全性。型が**正準述語 `Complete Prg embed spec cost`**(共有層 `risc_bridge.lang`、
///              = ∀ Minsky p s. spec(cost)(embed p)(cEnc s) の観測 = Minsky の 1 ステップ)の形で、
///              予約語 `embed` と言語 `spec` を参照。命題は emb/spec から決まり作者は証明だけ。Minsky が TC ゆえ自言語も TC。
fn contract_status(env: &affidavit::kernel::env::Env) -> [(&'static str, bool); 6] {
    [
        ("main", env.get("main").is_some()),
        ("spec", env.get("spec").is_some()),
        ("compiler", compiler_targets_rprog(env)),
        ("embed", embed_translates_minsky(env)),
        ("satisfaction", satisfaction_is_canonical(env)),
        ("complete", complete_is_canonical(env)),
    ]
}

/// `embed` が「フレームワーク固定の基準 TC モデル `CP`(2カウンタ Minsky 機械)を自言語の
/// complete が「正準完全性述語 `Complete`(共有層 `risc_bridge.lang` で固定)を、予約語 `embed` と
/// 言語 `spec` に適用した命題」の証明であることを検査する。`Complete Prg embed spec cost` =
/// 「∀ Minsky p s. spec(cost)(embed p)(cEnc s) のスナップショット = Minsky の 1 ステップ」。
/// 型の頭が `Complete` で引数に `embed`/`spec` を含むこと ⇒ 基準 TC モデル・符号化・観測は偽造不能。
fn complete_is_canonical(env: &affidavit::kernel::env::Env) -> bool {
    use affidavit::kernel::reduce::conv;
    use affidavit::kernel::term::{spine, Term};
    // Prg = compiler の定義域(自言語のプログラム型)。
    let Some(Term::Pi(_, cdom, _)) = env.type_of_const("compiler") else {
        return false;
    };
    let prg = (*cdom).clone();
    // complete の型 = (Complete Prg emb exec cost) の形で、頭・各引数を conv で厳密一致検査。
    // (「どこかに embed がある」ではなく、第1=Prg・第2=embed・第3=spec と定義的に等しいこと。)
    let Some(ty) = env.type_of_const("complete") else {
        return false;
    };
    let (head, args) = spine(&ty);
    matches!(head, Term::Const(ref c) if c == "Complete")
        && args.len() >= 3
        && conv(env, &args[0], &prg)
        && conv(env, &args[1], &Term::Const("embed".into()))
        && conv(env, &args[2], &Term::Const("spec".into()))
}

/// プログラム型(= `compiler` の定義域)へ写す関数」であることを検査する。基準モデルは共有層に
/// 固定されているので、作者は翻訳を与えるだけ(偽の TC モデルを持ち込めない)。
fn embed_translates_minsky(env: &affidavit::kernel::env::Env) -> bool {
    use affidavit::kernel::term::{spine, Term};
    // embed : CP → D
    let Some(Term::Pi(_, dom, cod)) = env.type_of_const("embed") else {
        return false;
    };
    // 定義域は固定 Minsky プログラム CP
    if !matches!(spine(&dom).0, Term::Const(ref c) if c == "CP") {
        return false;
    }
    // 終域は compiler の定義域(= 自言語のプログラム型)に一致
    let Some(Term::Pi(_, cdom, _)) = env.type_of_const("compiler") else {
        return false;
    };
    matches!((spine(&cod).0, spine(&cdom).0),
        (Term::Const(a), Term::Const(b)) if a == b)
}

/// `compiler` が存在し、その終域(∀ を剥がした最終戻り型)が固定ターゲット `RProg`(公理1)か。
/// satisfaction が「正準命題」かを検証する。命題は作者が自由に書くものではなく、
/// **`spec` と `compiler`(と固定機械 `run`)から一意に決まる**べき ―― 共有層の述語
/// `Sat Src compiler spec`(= ∀ fuel p s. run fuel (compiler p) s = spec fuel p s)が
/// その正準形。Src は `compiler : Src → RProg` の定義域から取る。`satisfaction` の型が
/// この正準命題と**定義的に等しい**ことを `conv` で確認する(空虚・捏造命題を排除)。
fn satisfaction_is_canonical(env: &affidavit::kernel::env::Env) -> bool {
    use affidavit::kernel::reduce::conv;
    use affidavit::kernel::term::Term;
    use std::rc::Rc;
    // 前提: 正準述語 Sat と spec が存在
    if env.get("Sat").is_none() || env.get("spec").is_none() {
        return false;
    }
    // Src = compiler の定義域(compiler : Src → RProg)
    let Some(Term::Pi(_, dom, _)) = env.type_of_const("compiler") else {
        return false;
    };
    // expected = (Sat Src compiler spec)
    let app = |f: Term, a: Term| Term::App(Rc::new(f), Rc::new(a));
    let expected = app(
        app(
            app(Term::Const("Sat".into()), (*dom).clone()),
            Term::Const("compiler".into()),
        ),
        Term::Const("spec".into()),
    );
    let Some(actual) = env.type_of_const("satisfaction") else {
        return false;
    };
    conv(env, &actual, &expected)
}

fn compiler_targets_rprog(env: &affidavit::kernel::env::Env) -> bool {
    use affidavit::kernel::term::{spine, Term};
    let Some(ty) = env.type_of_const("compiler") else {
        return false;
    };
    let mut t = ty;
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
    matches!(spine(&t).0, Term::Const(ref c) if c == "RProg")
}

fn run_asm(args: &[String]) -> ExitCode {
    let Some(path) = args.get(2) else {
        eprintln!("usage: affidavit asm <file.s> [input ...]");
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
    f: fn(&affidavit::kernel::env::Env, &str) -> Result<Vec<i64>, String>,
) -> ExitCode {
    let Some(prog) = args.get(2) else {
        eprintln!("usage: affidavit native <prog>");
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
        eprintln!("usage: affidavit load <files..> -- <prog>");
        return ExitCode::FAILURE;
    };
    let files: Vec<std::path::PathBuf> = rest[..sep].iter().map(Into::into).collect();
    let Some(prog) = rest.get(sep + 1) else {
        eprintln!("usage: affidavit load <files..> -- <prog>");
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
    use affidavit::kernel::nterm::{napp, nconst, NTerm};
    use affidavit::metacc::reflect_rprog;
    let Some(prog) = args.get(2) else {
        eprintln!("usage: affidavit risc <prog>");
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
    use affidavit::metacc;
    let Some(prog) = args.get(2) else {
        eprintln!("usage: affidavit bootstrap <prog>");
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
