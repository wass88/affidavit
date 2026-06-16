# compiler-proof — 実装計画

> 設計(DESIGN/PROOF/BOOTSTRAP/DECISIONS)を Rust 実装に落とす詳細計画。
> 各 Phase は「主要型 → 実装手順 → 完了条件(DoD) → テスト」で構成。
> 二大難所は **P1(CICカーネル)** と **P3(メタコンパイラ)**。ここに時間を割く。

## 方針

- **単一 crate**、`std` のみ。外部依存は原則ゼロ(S式パーサも自作=言語の純度を保つ)。
  - 例外候補: テストの可読性向上のための `insta`(スナップショット)程度。必須ではない。
- **TDD**: 各 Phase は「動く実証(DoD)」を先にテストとして書いてから実装を埋める。
- **TCB を汚さない**: `reg/vm.rs` と `kernel/{check,reduce}.rs` は他モジュール非依存の純粋関数群に隔離。
- 各 Phase は前 Phase の DoD グリーンを前提に積む(P0→P1→P2→P3→P4)。

```
src/
├── main.rs            CLI: run / check / asm / bootstrap
├── sexp.rs            S式 字句+構文(全レイヤー共通の記法)
├── reg/  { isa, vm, asm }                 [P0] 公理1
├── kernel/ { term, reduce, check, inductive, env }  [P1] 公理2
├── meta/ { loader }                        [P2] .lang/.compiler/.proof → kernel env
├── proof/ { goal, verify }                 [P2] ゴール命題生成 + 検証
├── driver.rs                               [P2] フロー結線
└── metacc/ { repr, codegen, correct }      [P3-P4] メタコンパイラ ⟦·⟧_meta
examples/ { adder.lang, adder.compiler, adder.proof, prog.cp }
tests/    { p0_vm, p1_kernel, p2_adder, p3_metacc, p4_selfhost }
```

---

## P0 — Layer0 レジスタマシン(公理1)

最小・最重要の土台。手書き命令列が走るところまで。

### 主要型 (`reg/isa.rs`)
```rust
pub type Word = i64;
pub type Reg  = u32;          // 無限レジスタ(遅延確保)
pub enum Instr {
    Set(Reg, Word), Mov(Reg, Reg),
    Add(Reg, Reg, Reg), Sub(Reg, Reg, Reg), Mul(Reg, Reg, Reg),
    Ld(Reg, Reg), St(Reg, Reg),
    Jz(Reg, usize), Jmp(usize),
    In(Reg), Out(Reg), Hlt,
}
```

### VM (`reg/vm.rs`)
```rust
pub struct Vm {
    regs: Vec<Word>,     // 不足時は 0 埋めで伸長 = 無限レジスタ
    mem:  Vec<Word>,     // フラットメモリ(同上)
    pc:   usize,
    input:  VecDeque<Word>,
    output: Vec<Word>,
    steps:  u64,         // ステップ計数(暴走検出/証明の measure と対応)
}
pub enum Halt { Hlt, OutOfFuel, BadPc }
impl Vm { pub fn run(&mut self, prog: &[Instr], fuel: u64) -> Halt }
```
- `step()` を1命令=1関数 match で実装。`run()` は fuel 付きループ。
- レジスタ/メモリは「読み時に範囲外なら 0、書き時に伸長」で無限を表現。

### アセンブラ (`reg/asm.rs`)
- ニーモニックのテキスト → `Vec<Instr>`。`label:` と `Jz r, label`/`Jmp label` のラベル解決(2パス)。
- コメント `;`、空行スキップ。EXAMPLE-adder §2 のスニペットがそのまま通る記法。

### DoD / テスト (`tests/p0_vm.rs`)
- [ ] `push 6` 相当 → メモリとspが正しく動く
- [ ] EXAMPLE §2 の `addop` で `M[sp-2]+M[sp-1]` がトップに乗る
- [ ] `1+2+3` を **手書きした** 完全命令列が `output == [6]` で `Hlt`
- [ ] `Jz`/`Jmp` のループ(例: カウントダウン)が止まる
- [ ] fuel 切れで `OutOfFuel`

---

## P1 — CIC カーネル(公理2)★最難所

証明を検査する心臓部。小さく正しく。term mode のみ(tactic なし)。

### 項表現 (`kernel/term.rs`) — de Bruijn インデックス
```rust
pub enum Term {
    Var(usize),                       // de Bruijn
    Sort(u8),                         // 0=Prop, 1=Type0, 2=Type1 ...(最小の宇宙階層)
    Pi  (Box<Term>, Box<Term>),       // ∀(x:A). B   依存関数型
    Lam (Box<Term>, Box<Term>),       // λ(x:A). t
    App (Box<Term>, Box<Term>),
    Const(Sym),                       // 環境のグローバル(定義/帰納型/コンストラクタ)
    Elim (Sym, Box<Term>, Vec<Term>), // 帰納型 I の再帰子: 動機 + 各枝 + 対象
    Fix  (Box<Term>, Box<Term>),      // 構造再帰(停止性は構造的減少でチェック)
}
```
> 等式型 `Eq`/`refl`/`subst` は「組み込み帰納型」として `inductive` で導入し、
> term には特別扱いを入れない(カーネルを小さく保つ)。

### 環境 (`kernel/env.rs`)
- `Const` の解決表: 定義(δ簡約用の本体)/ 帰納型宣言 / コンストラクタ型 / 再帰子規則。

### 簡約器 (`kernel/reduce.rs`)
- `whnf`(弱頭正規形)と `normalize`(完全正規化)。
- β(App+Lam)、δ(Const 展開)、ι(Elim がコンストラクタに当たって枝を選ぶ)、Fix 展開(減少引数がコンストラクタ時のみ)。
- **definitional equality**: `conv(a, b)` = 両者を whnf 比較しながら再帰(必要十分な範囲で)。
- ★ これが P3 の種火(`eval(meta meta)`)にも使われる同じ評価器。

### 帰納型と再帰子生成 (`kernel/inductive.rs`)
- `Inductive` 宣言(名前・パラメータ・アリティ・コンストラクタ型)を受け、
  - コンストラクタの型を環境登録
  - **再帰子(eliminator)の型を自動生成**(構造帰納/数学的帰納はこれで賄う)
  - 再帰子の ι 簡約規則を登録
- positivity チェック(コンストラクタ引数に自己が負位置で出ないこと)= 健全性の要。

### 型検査 (`kernel/check.rs`) — 双方向
```rust
fn infer(env, ctx, t: &Term) -> Result<Term /*type*/, TypeError>;
fn check(env, ctx, t: &Term, want: &Term) -> Result<(), TypeError>;  // conv で照合
```
- 各構文の型付け規則(Var/Sort/Pi/Lam/App/Const/Elim/Fix)。
- `check` は `infer` して `conv(got, want)`。Curry–Howard: 「証明項が命題型に check 通過」=証明成立。

### DoD / テスト (`tests/p1_kernel.rs`)
- [ ] `Nat`(O/S)を inductive 宣言 → 再帰子が生成される
- [ ] `plus` を Fix で定義 → `normalize(plus 1 2) == 3`
- [ ] 等式 `Eq`/`refl` を導入 → `refl : Eq Nat 3 3` が型検査を通る
- [ ] `plus_O_n`(`∀n. plus O n = n`)の証明項が **通り**、間違った証明項が **落ちる**
- [ ] `Expr`(Lit/Add)を宣言 → その構造帰納原理で簡単な命題が証明できる
- [ ] positivity 違反の inductive が **拒否** される

---

## P2 — 方式A で adder を動かす(証明しないと動かない esolang 成立)

ここまでで「遊べる」マイルストーン。コンパイラは CIC 関数、driver が評価器で実行(まだ Layer0 機械語化はしない=方式A)。

### S式ローダ (`sexp.rs` + `meta/loader.rs`)
- `sexp.rs`: トークナイザ + 木パーサ(`(a (b c) 1)` → `Sexp`)。
- `loader.rs`: `inductive`/`define`/`theorem`/`syntax` フォームを読み、kernel env に登録。
  - `syntax`(token/rule)→ 具象構文パーサを構築(adder は left-assoc 加算)。

### ゴール命題生成 (`proof/goal.rs`)
- ユーザーの `Step`/`Match`/`emit` の名前を受け、PROOF §2.2(部分関数版)の
  `cc-init`/`cc-step`/`cc-final` の**型(命題)を固定生成**。ユーザーは命題を選べない。

### 検証 (`proof/verify.rs`)
- `.proof` の各証明項を `check(env, ctx, proof, expected_goal_type)` に投げる。
- 3つ全通過で `Verified`、1つでも落ちれば `Rejected`(→ driver が実行拒否)。

### ドライバ (`driver.rs`)
```
load(.lang) → env に Expr/Step/syntax 登録
load(.compiler) → env に emit(=⟦·⟧_user) 登録
load(.proof) → Match + 3定理の証明項
goal::build(env) → 期待型3つ
verify → 不合格なら STOP(実行拒否)
合格: code := normalize(env, App(emit, parse_user(prog)))   // CIC評価でコンパイル
reflect(code) → Vec<Instr>                                  // CIC の Code 項 → reg::Instr
reg::Vm::run → output を表示
```
- `reflect`: 帰納型 `Code`/`Instr`(CIC 側)の正規形を Rust の `reg::Instr` に写す変換。

### サンプル (`examples/`)
- `adder.lang` / `adder.compiler` / `adder.proof`(EXAMPLE-adder の S式を実体化)/ `prog.cp = "1+2+3"`。

### DoD / テスト (`tests/p2_adder.rs`)
- [ ] 3定理そろった `adder.proof` で `run prog.cp` → `6`
- [ ] `cc-step` を1つ削ると **実行拒否**(証明しないと動かないことの実証)
- [ ] 誤ったコンパイラ(`Add` を引き算で実装)では証明が **通らず** 拒否
- [ ] `2+2`, `0`, `9+9+9+9` 等の回帰

---

## P3 — メタコンパイラ ⟦·⟧_meta(CICₛ → Layer0)★最難所

CICₛ 関数を Layer0 機械語へ落とす検証済みコンパイラ。BOOTSTRAP §1/§7 の詰めどころを確定する。

### データ表現規約 (`metacc/repr.rs`)
- 帰納型の値を Layer0 メモリ上にどう置くか。採用案: **タグ付きヒープセル**
  `[tag, arg0, arg1, ...]` を連続語で確保、参照はアドレス(Word)。
  - 例: `Lit n` = `[0, n]`, `Add a b` = `[1, ptra, ptrb]`, `O`=`[0]`, `S k`=`[1, ptrk]`。
- ヒープポインタ規約(hp レジスタ)、スタック規約(sp、P0 と同じ)を固定。

### コード生成 (`metacc/codegen.rs`)
- CICₛ(match / Fix / App / コンストラクタ / プリミティブ)を Layer0 命令へ:
  - `match` → タグを `Ld` で読み `Jz`/`Jmp` で分岐
  - コンストラクタ → ヒープ確保 + フィールド書き込み
  - 構造 `Fix` → 呼び出し規約付き再帰(戻りアドレスをスタックに)。全域なので深さ有限。
  - プリミティブ `plus` 等 → `Add` 等へ直マップ
- 出力は Layer0 `Vec<Instr>`(CIC の `Code` 項としても表現できる形)。

### 正当性証明 (`metacc/correct.rs` + `examples/metacc.proof`)
- 命題(BOOTSTRAP §4): `∀ f∈CICₛ, in. eval_cic(f,in)=v → 機械語実行が同じ v を観測`。
- CICₛ の簡約 ⟶_cic と Layer0 ⟶ₜ の forward simulation。**言語作者が一度書く**。
- カーネルで型検査して受理(ユーザーには課さない)。

### DoD / テスト (`tests/p3_metacc.rs`)
- [ ] `⟦·⟧_meta` で adder の `⟦·⟧_user` を機械語化 → その機械語が `1+2+3 → 6`
- [ ] 任意の小さな CICₛ 関数(`plus`, `length`, `map`)が機械語化されて正しく動く
- [ ] メタ正当性証明がカーネルを通る / 壊した codegen では証明が落ちる

---

## P4 — self-host ブートストラップ(完成点)

### 手順 (`metacc/` + `main.rs bootstrap`)
- `meta.layer0 := normalize(env, App(meta, meta))` を **公理2 の評価器で一度だけ**計算(種火)。
- `reflect` で `Vec<Instr>` 化し、ファイルにキャッシュ(BOOTSTRAP §7-4)。
- 以降: ユーザーの `⟦·⟧_user` を `meta.layer0`(Layer0 VM 実行)に食わせて `compiler.layer0` を得て、
  それを VM で走らせてユーザープログラムをコンパイル → さらに実行。

### DoD / テスト (`tests/p4_selfhost.rs`)
- [ ] `meta.layer0 = eval(meta meta)` が生成・キャッシュされる
- [ ] **Layer0 上で動く** `meta.layer0` が adder の `⟦·⟧_user` を機械語化できる
- [ ] フル経路(§BOOTSTRAP §3 の1–6)で `1+2+3 → 6`、コンパイラが Layer0 上で動いている
- [ ] 不動点確認: `meta.layer0` で `⟦·⟧_meta` 自身を再コンパイルしても等価(self-host 安定)

---

## マイルストーンと相対規模

| Phase | 規模 | 主リスク |
|-------|------|---------|
| P0 | 小 | 低(素直) |
| P1 | 特大 | **高**(inductive/再帰子/conv の正しさ=TCB) |
| P2 | 中 | 中(S式・ゴール生成・reflect の結線) |
| P3 | 特大 | **高**(データ表現と再帰の機械語化、メタ正当性証明) |
| P4 | 中 | 中(種火の安定・キャッシュ) |

推奨: **P0→P1 を厚く**(土台と TCB)。P2 で一度「遊べる」状態に到達して設計を実証し、
そこから P3/P4 の本丸に向かう。各 Phase の DoD テストがレグレッションの壁になる。
```
