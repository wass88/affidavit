//! 予約語の契約(run の要件)の検査。
//!
//! 言語ファイル+プログラムファイルをロードした環境が、次の 6 語をこの型で持つときだけ実行できる。
//!
//! | 語           | 要件                                                                  |
//! |--------------|-----------------------------------------------------------------------|
//! | main         | 型 = Src(compiler の定義域)                                          |
//! | spec         | 型 = Nat → Src → List → Obs、かつ δ 閉包が機械層と compiler に触れない |
//! | compiler     | 型 = Src → RProg                                                     |
//! | embed        | 型 = CP → Src                                                        |
//! | satisfaction | 型 = Sat Src compiler spec _(conv で厳密一致)                        |
//! | complete     | 型 = Complete Src embed spec _(conv で厳密一致)                      |

use crate::kernel::env::{Decl, Env};
use crate::kernel::reduce::conv;
use crate::kernel::term::{spine, Term};
use std::collections::HashSet;
use std::rc::Rc;

/// 1 語の検査結果。
pub struct Item {
    pub name: &'static str,
    pub ok: bool,
    /// 不合格の理由(合格なら空)
    pub why: String,
}

fn c(name: &str) -> Term {
    Term::Const(name.into())
}
fn arrow(a: Term, b: Term) -> Term {
    // 非依存の Π。本体は束縛変数を参照しないので de Bruijn のずれは生じない。
    Term::Pi("_".into(), Rc::new(a), Rc::new(b))
}
fn item(name: &'static str, r: Result<(), String>) -> Item {
    match r {
        Ok(()) => Item { name, ok: true, why: String::new() },
        Err(why) => Item { name, ok: false, why },
    }
}

/// compiler : Src → RProg の Src。
fn source_type(env: &Env) -> Result<Term, String> {
    let ty = env.type_of_const("compiler").ok_or("`compiler` is not defined")?;
    let Term::Pi(_, dom, cod) = &ty else {
        return Err("`compiler` is not a function".into());
    };
    if !conv(env, cod, &c("RProg")) {
        return Err("`compiler` must return RProg (the fixed RISC machine)".into());
    }
    Ok((**dom).clone())
}

fn check_typed(env: &Env, name: &str, want: &Term) -> Result<(), String> {
    let ty = env.type_of_const(name).ok_or(format!("`{}` is not defined", name))?;
    if conv(env, &ty, want) {
        Ok(())
    } else {
        Err(format!("`{}` has the wrong type", name))
    }
}

/// 型の頭が `head` で、先頭 3 引数が `a0 a1 a2` と定義的に等しく、引数がちょうど 4 個か。
fn check_canonical(env: &Env, name: &str, head: &str, a: [Term; 3]) -> Result<(), String> {
    let ty = env.type_of_const(name).ok_or(format!("`{}` is not defined", name))?;
    let (h, args) = spine(&ty);
    if !matches!(h, Term::Const(ref x) if x == head) || args.len() != 4 {
        return Err(format!("the type of `{}` must be ({} …)", name, head));
    }
    for (i, want) in a.iter().enumerate() {
        if !conv(env, &args[i], want) {
            return Err(format!("argument {} of ({} …) does not match", i + 1, head));
        }
    }
    Ok(())
}

fn consts_in(t: &Term, out: &mut Vec<String>) {
    match t {
        Term::Var(_) | Term::Sort(_) => {}
        Term::Const(n) => out.push(n.to_string()),
        Term::Pi(_, a, b) | Term::Lam(_, a, b) | Term::App(a, b, _) => {
            consts_in(a, out);
            consts_in(b, out);
        }
    }
}

/// 名前から δ・型・構成子を辿って到達できる定数全部。
fn closure(env: &Env, start: &str) -> HashSet<String> {
    let mut seen = HashSet::new();
    let mut todo = vec![start.to_string()];
    while let Some(n) = todo.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        let mut next = Vec::new();
        match env.get(&n) {
            Some(Decl::Def { ty, body }) => {
                consts_in(ty, &mut next);
                consts_in(body, &mut next);
            }
            Some(Decl::Axiom { ty }) => consts_in(ty, &mut next),
            Some(Decl::Ind(info)) => next.extend(info.ctors.iter().cloned()),
            Some(Decl::Ctor(info)) => {
                consts_in(&info.ty, &mut next);
                next.push(info.ind.clone());
            }
            Some(Decl::Rec { ind, ty }) => {
                consts_in(ty, &mut next);
                next.push(ind.clone());
            }
            None => {}
        }
        todo.extend(next);
    }
    seen
}

/// spec の意味は機械に依存してはならない: δ 閉包に機械層の名前も compiler も現れない。
fn check_spec_independent(env: &Env, machine: &HashSet<String>) -> Result<(), String> {
    let reach = closure(env, "spec");
    let mut bad: Vec<&String> = reach
        .iter()
        .filter(|n| machine.contains(*n) || n.as_str() == "compiler")
        .collect();
    bad.sort();
    match bad.first() {
        None => Ok(()),
        Some(n) => Err(format!("`spec` depends on the machine (`{}`); the meaning of a language must not mention RISC", n)),
    }
}

/// 6 語すべてを検査する。
pub fn check_contract(env: &Env, machine: &HashSet<String>) -> Vec<Item> {
    let src = source_type(env);
    let with_src = |f: &dyn Fn(Term) -> Result<(), String>| match &src {
        Ok(s) => f(s.clone()),
        Err(e) => Err(e.clone()),
    };
    vec![
        item("main", with_src(&|s| check_typed(env, "main", &s))),
        item("spec", with_src(&|s| {
            check_typed(env, "spec", &arrow(c("Nat"), arrow(s, arrow(c("List"), c("Obs")))))?;
            check_spec_independent(env, machine)
        })),
        item("compiler", src.clone().map(|_| ())),
        item("embed", with_src(&|s| check_typed(env, "embed", &arrow(c("CP"), s)))),
        item("satisfaction", with_src(&|s| check_canonical(env, "satisfaction", "Sat", [s, c("compiler"), c("spec")]))),
        item("complete", with_src(&|s| check_canonical(env, "complete", "Complete", [s, c("embed"), c("spec")]))),
    ]
}
