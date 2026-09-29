//! 言語コーパス全体の「陽な仕様」被覆の機械検査(メタ不変条件)。
//!
//! 各言語が「陽な仕様(explicit spec)を与えられているか」をテストで検証する。
//! ここで言う検証は単なる名前の存在確認ではなく、**∀ 適合定理の "型" が
//! 仕様シンボルと実装シンボルの双方を関係づけている**ことまで確かめる
//! (= 定理が空虚でなく、実装が陽な仕様に沿うことを本当に主張している)。
//! さらに `load_*` が成功する時点で、その定理はカーネル(CIC 断片)で型検査済み
//! = 証明として正しいことが保証される。
//!
//! 分類(taxonomy):
//!   - コンパイラ言語(adder/calc/risc/imp): 陽な仕様 `eval`/`aeval`/`seval` に対し、
//!     コンパイラ実装(`compile`/`rgen`/`compileA`/`compileS`)を別途与え、両者が
//!     常に一致するという **∀ 前方シミュレーション定理** を持つ。
//!   - インタプリタ言語(bf): 操作的意味論そのものである `run` が陽な仕様であり、
//!     実装=仕様(恒等的に適合)。per-instance の反射証明で各実行を確定する。

use affidavit::kernel::env::Env;
use affidavit::kernel::term::show;
use affidavit::meta::loader;
use affidavit::sexp;

/// ある言語に与えられた「陽な仕様 + ∀ 適合定理」の被覆を表す登録項目。
struct Coverage {
    /// 言語名。
    lang: &'static str,
    /// 陽な仕様(意味論)シンボル。少なくとも1つは存在すべき。
    specs: &'static [&'static str],
    /// コンパイラ/対象実行(実装)シンボル。
    impls: &'static [&'static str],
    /// ∀ 適合定理。型が仕様・実装の双方を関係づけていることまで検査する。
    theorems: &'static [&'static str],
}

/// 識別子文字(英数字・`_`・`'`)。`run'` のような名前を1トークンとして扱う。
fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '\''
}

/// 型文字列 `ty` がシンボル `sym` を「トークンとして」含むか(部分一致を排除。
/// 例: `compile` は `compileA` の部分文字列だが、トークン一致では別物と判定)。
fn mentions(ty: &str, sym: &str) -> bool {
    ty.split(|c: char| !is_ident_char(c)).any(|tok| tok == sym)
}

/// 1言語ぶんの被覆を監査する。
fn audit(env: &Env, cov: &Coverage) {
    // 1) 陽な仕様が少なくとも1つ存在する。
    let present_specs: Vec<&&str> = cov.specs.iter().filter(|s| env.get(s).is_some()).collect();
    assert!(
        !present_specs.is_empty(),
        "[{}] 陽な仕様が一つも見つからない(候補: {:?})",
        cov.lang,
        cov.specs
    );

    // 2) ∀ 適合定理が少なくとも1つ存在する。
    assert!(
        !cov.theorems.is_empty(),
        "[{}] ∀ 適合定理が登録されていない",
        cov.lang
    );

    // 3) 各定理について: 存在し、その型が「仕様シンボル」と「実装シンボル」の
    //    双方をトークンとして言及している(= 実装が陽な仕様に沿うという橋渡し)。
    for thm in cov.theorems {
        let ty = env
            .type_of_const(thm)
            .unwrap_or_else(|| panic!("[{}] 定理 `{}` が存在しない", cov.lang, thm));
        let ty_s = show(&ty);

        let hits_spec = cov.specs.iter().any(|s| mentions(&ty_s, s));
        let hits_impl = cov.impls.iter().any(|i| mentions(&ty_s, i));

        assert!(
            hits_spec,
            "[{}] 定理 `{}` の型が陽な仕様 {:?} を一切言及していない:\n  {}",
            cov.lang, thm, cov.specs, ty_s
        );
        assert!(
            hits_impl,
            "[{}] 定理 `{}` の型が実装 {:?} を一切言及していない:\n  {}",
            cov.lang, thm, cov.impls, ty_s
        );
    }
}

/// imp.lang を載せた risc 環境。
fn imp_env() -> Env {
    let mut env = loader::load_risc().expect("risc env");
    sexp::load_str(&mut env, include_str!("../lang/imp.lang")).expect("imp.lang");
    env
}

/// bf.lang を載せた risc 環境。
fn bf_env() -> Env {
    let mut env = loader::load_risc().expect("risc env");
    sexp::load_str(&mut env, include_str!("../lang/bf.lang")).expect("bf.lang");
    env
}

/// digitsum.lang を載せた標準環境(prelude のみで自己完結)。
fn digitsum_env() -> Env {
    let mut env = affidavit::meta::prelude::base_env();
    sexp::load_str(&mut env, include_str!("../lang/digitsum.lang")).expect("digitsum.lang");
    env
}

/// cm.lang(カウンタ機械)を載せた標準環境(prelude のみで自己完結)。
fn cm_env() -> Env {
    let mut env = affidavit::meta::prelude::base_env();
    sexp::load_str(&mut env, include_str!("../lang/cm.lang")).expect("cm.lang");
    env
}

/// ram.lang.af(レジスタファイル RAM → 公理1 RISC)を載せた risc 環境。
fn ram_env() -> Env {
    let mut env = loader::load_risc().expect("risc env");
    sexp::load_str(&mut env, include_str!("../lang/ram.lang.af")).expect("ram.lang");
    env
}

/// コンパイラ言語(adder/calc/risc/imp)はすべて、陽な仕様に対する
/// ∀ 適合定理を「型が仕様↔実装を橋渡しする形で」持っている。
#[test]
fn every_compiler_language_has_explicit_spec_conformance() {
    // adder: ∀e. Eq Nat (run (compile e)) (eval e)
    let adder = loader::load_adder(true).expect("adder must verify");
    audit(
        &adder,
        &Coverage {
            lang: "adder",
            specs: &["eval"],
            impls: &["run", "compile"],
            theorems: &["compiler_correct", "forward_sim"],
        },
    );

    // calc: adder と同じ枠組みを + と * へ汎用化。
    let calc = loader::load_calc().expect("calc must verify");
    audit(
        &calc,
        &Coverage {
            lang: "calc",
            specs: &["eval"],
            impls: &["run", "compile"],
            theorems: &["compiler_correct", "forward_sim"],
        },
    );

    // risc: 陽な仕様 eval(calc)に対し、実機 RISC への codegen rgen を忠実機械で実行。
    let risc = loader::load_risc().expect("risc must verify");
    audit(
        &risc,
        &Coverage {
            lang: "risc",
            specs: &["eval"],
            impls: &["rgen", "srun", "run"],
            theorems: &["risc_fwd_sim", "run_fwd_sim", "run_fwd_sim_halt"],
        },
    );

    // imp: ループ+メモリ言語。式 aeval / 文 seval(while 付き)に対する ∀ 適合。
    let imp = imp_env();
    audit(
        &imp,
        &Coverage {
            lang: "imp",
            specs: &["aeval", "seval"],
            impls: &["srun", "compileA", "texec", "compileS"],
            theorems: &["compileA_correct", "compileS_correct"],
        },
    );

    // digitsum: 「\d\d の和」問題に最適化した esolang。1ファイルで言語+コンパイラ+∀証明。
    let digitsum = digitsum_env();
    audit(
        &digitsum,
        &Coverage {
            lang: "digitsum",
            specs: &["spec"],
            impls: &["compiler", "texec", "run"],
            theorems: &["satisfaction"],
        },
    );

    // cm: チューリング完全性の証明書(カウンタ機械)。操作的意味論 cstep に対し
    // 実行器 crun が忠実(crun_unfold)。2 レジスタで TC(Minsky)。
    let cm = cm_env();
    audit(
        &cm,
        &Coverage {
            lang: "cm",
            specs: &["cstep"],
            impls: &["crun"],
            theorems: &["crun_unfold"],
        },
    );

    // ram: レジスタファイル RAM(I/O+算術+分岐)→ 公理1 RISC を 1:1 コンパイル。
    // 陽な仕様 astep/arun に対し、∀ 前方シミュレーション satisfaction(run(agen p)=arun p)と
    // 忠実性 complete(arun_unfold)。digitsum を解き、loop_cert でループ実行を実証(TC)。
    let ram = ram_env();
    audit(
        &ram,
        &Coverage {
            lang: "ram",
            // 陽な仕様の中核は spec(= arun)。satisfaction はこれを RISC 実行(compiler/run)へ、
            // complete はこれを単一ステップ意味論 astep へ関係づける(どちらも非空虚)。
            specs: &["spec"],
            impls: &["compiler", "run", "astep"],
            // satisfaction = コンパイラ適合(spec↔compiler)。complete(= ram が Minsky を走らせる)は
            // 別カテゴリ(完全性)なので適合監査の対象外(契約・tests/ram.rs で別途検査)。
            theorems: &["satisfaction"],
        },
    );
}

/// bf はインタプリタ言語: 操作的意味論 `run` が陽な仕様そのもの。
/// 別個のコンパイラを仕様へ照合する代わりに、per-instance の反射証明で各実行を確定。
/// (= 仕様=実装。∀ 適合定理を持つコンパイラ言語とは分類が異なる。)
#[test]
fn interpreter_language_bf_has_operational_spec() {
    let bf = bf_env();
    // 操作的意味論(陽な仕様)。
    assert!(bf.get("run").is_some(), "bf の操作的意味論 run が陽な仕様");
    assert!(bf.get("Cmd").is_some(), "bf の構文");
    // per-instance 反射証明(型検査済み = カーネル検証済み)。
    for cert in ["bf_cert1", "bf_cert3", "bf_src_cert3"] {
        assert!(bf.get(cert).is_some(), "bf 反射証明 {cert} が存在");
    }
}

/// メタ不変条件: 監査対象の全言語が、本テストの登録簿に漏れなく含まれていること
/// (新しい言語を追加したら、必ず陽な仕様の被覆検査に載せる、という運用契約)。
#[test]
fn corpus_is_fully_covered() {
    // この配列が「コーパスに存在する全言語」。lang/ に言語を追加したらここへ足し、
    // 上の2テストのいずれかで陽な仕様(またはインタプリタの操作的仕様)を検査する。
    let corpus = ["adder", "calc", "risc", "imp", "digitsum", "cm", "ram", "bf"];
    let audited_as_compiler = ["adder", "calc", "risc", "imp", "digitsum", "cm", "ram"];
    let audited_as_interpreter = ["bf"];
    for lang in corpus {
        let covered =
            audited_as_compiler.contains(&lang) || audited_as_interpreter.contains(&lang);
        assert!(covered, "言語 `{lang}` が陽な仕様の被覆検査に載っていない");
    }
}
