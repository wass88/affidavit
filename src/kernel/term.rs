//! CIC コア項(de Bruijn インデックス)。
//! 宇宙は `Sort(u32)`(0=Prop相当)。等式・データはすべて帰納型/定義で導入し、
//! コアには特別扱いを入れない(カーネルを小さく保つ)。

use std::rc::Rc;

pub type Name = String;

/// コア項。
#[derive(Clone, Debug)]
pub enum Term {
    /// de Bruijn 変数(0 = 最も内側の束縛)
    Var(usize),
    /// 宇宙 Sort(i):Sort(i+1)
    Sort(u32),
    /// 依存関数型 ∀(x:A).B。`Name` は表示用、変換判定では無視。
    Pi(Name, Rc<Term>, Rc<Term>),
    /// λ(x:A).t
    Lam(Name, Rc<Term>, Rc<Term>),
    /// 適用
    App(Rc<Term>, Rc<Term>, usize),
    /// グローバル定数(定義/帰納型/コンストラクタ/再帰子)
    Const(Name),
}

use Term::*;

pub fn var(i: usize) -> Term {
    Var(i)
}
pub fn sort(u: u32) -> Term {
    Sort(u)
}
pub fn cst(s: &str) -> Term {
    Const(s.to_string())
}
pub fn pi(n: &str, a: Term, b: Term) -> Term {
    Pi(n.to_string(), Rc::new(a), Rc::new(b))
}
pub fn lam(n: &str, a: Term, b: Term) -> Term {
    Lam(n.to_string(), Rc::new(a), Rc::new(b))
}
pub fn app(f: Term, a: Term) -> Term {
    Term::mk_app(Rc::new(f), Rc::new(a))
}
/// 複数引数の適用 f a1 a2 ...
pub fn apps(f: Term, args: &[Term]) -> Term {
    args.iter().fold(f, |acc, a| app(acc, a.clone()))
}

impl Term {
    /// 適用ノードを作る(自由変数の上界をキャッシュする)。
    pub fn mk_app(f: Rc<Term>, x: Rc<Term>) -> Term {
        let b = f.fv_bound().max(x.fv_bound());
        App(f, x, b)
    }

    /// 自由変数の上界: すべての自由変数 k について k < 返り値。閉じた項なら 0。
    /// App はキャッシュ済みなので O(1)、Pi/Lam は本体を辿る。
    pub fn fv_bound(&self) -> usize {
        match self {
            Var(k) => k + 1,
            Sort(_) | Const(_) => 0,
            Pi(_, a, b) | Lam(_, a, b) => a.fv_bound().max(b.fv_bound().saturating_sub(1)),
            App(_, _, b) => *b,
        }
    }

    /// de Bruijn シフト: `cutoff` 以上の自由変数を `d` だけずらす。
    /// 自由変数がすべて cutoff 未満の部分項は変わらないので作り直さない(共有する)。
    pub fn shift(&self, d: isize, c: usize) -> Term {
        if d == 0 || self.fv_bound() <= c {
            return self.clone();
        }
        match self {
            Var(k) => {
                if *k >= c {
                    Var((*k as isize + d) as usize)
                } else {
                    Var(*k)
                }
            }
            Sort(u) => Sort(*u),
            Const(s) => Const(s.clone()),
            Pi(n, a, b) => Pi(n.clone(), Rc::new(a.shift(d, c)), Rc::new(b.shift(d, c + 1))),
            Lam(n, a, b) => Lam(n.clone(), Rc::new(a.shift(d, c)), Rc::new(b.shift(d, c + 1))),
            App(f, x, _) => Term::mk_app(Rc::new(f.shift(d, c)), Rc::new(x.shift(d, c))),
        }
    }

    /// 束縛を1つ外す代入: 変数 `j` を `s` で置換し、それより外の変数を1つ減らす。
    /// β 簡約 `(λ.body) arg` は `body.subst(0, arg)`。
    /// 自由変数がすべて j 未満の部分項は変わらないので作り直さない(共有する)。
    pub fn subst(&self, j: usize, s: &Term) -> Term {
        if self.fv_bound() <= j {
            return self.clone();
        }
        match self {
            Var(k) => {
                if *k == j {
                    s.shift(j as isize, 0)
                } else if *k > j {
                    Var(*k - 1)
                } else {
                    Var(*k)
                }
            }
            Sort(u) => Sort(*u),
            Const(c) => Const(c.clone()),
            Pi(n, a, b) => Pi(n.clone(), Rc::new(a.subst(j, s)), Rc::new(b.subst(j + 1, s))),
            Lam(n, a, b) => Lam(n.clone(), Rc::new(a.subst(j, s)), Rc::new(b.subst(j + 1, s))),
            App(f, x, _) => Term::mk_app(Rc::new(f.subst(j, s)), Rc::new(x.subst(j, s))),
        }
    }

    /// β: `(λ.self) arg`
    pub fn open(&self, arg: &Term) -> Term {
        self.subst(0, arg)
    }
}

/// スパイン分解: `f a1 a2 ...` を `(f, [a1,a2,...])` に。
pub fn spine(t: &Term) -> (Term, Vec<Term>) {
    let mut args = Vec::new();
    let mut cur = t.clone();
    while let App(f, a, _) = cur {
        args.push((*a).clone());
        cur = (*f).clone();
    }
    args.reverse();
    (cur, args)
}

/// 人間可読表示(de Bruijn のまま、デバッグ用)。
pub fn show(t: &Term) -> String {
    match t {
        Var(k) => format!("#{}", k),
        Sort(u) => format!("Sort{}", u),
        Const(s) => s.clone(),
        Pi(n, a, b) => format!("Π({}:{}).{}", n, show(a), show(b)),
        Lam(n, a, b) => format!("λ({}:{}).{}", n, show(a), show(b)),
        App(_, _, _) => {
            let (h, args) = spine(t);
            let mut s = format!("({}", show(&h));
            for a in &args {
                s.push(' ');
                s.push_str(&show(a));
            }
            s.push(')');
            s
        }
    }
}
