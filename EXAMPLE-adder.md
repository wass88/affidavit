# adder — 通し例(4層を1本貫く設計実証)

> 目的: 最小の言語「adder(数値と + だけ)」を Layer1→Layer2→proof→Layer3 まで
> 実際に S 式で書き下し、設計の穴を炙り出す。
> ここで **S式メタ言語の具体文法**、**カーネルが要する推論規則**、
> **コンパイラの表現方法という核心的論点**が確定する。

対象言語: `1+2+3` のような左結合の自然数加算。観測 = 結果を出力テープに1語書く。

---

## 1. すべては CIC の上に乗る(重要な発見)

設計を具体化して判明したこと: **構文も意味論も、CIC(公理2)の標準機能だけで表せる**。
構文 = 帰納型、小ステップ意味論 = 帰納的述語(Inductive relation)。
特別な「意味論記述言語」を別途作る必要はない。S式は CIC 項のための1つの記法で足りる。

### 1.1 構文 = 帰納型
```scheme
(inductive Expr () Type
  (Lit (-> Nat Expr))            ; Lit n
  (Add (-> Expr Expr Expr)))     ; Add e1 e2
```

### 1.2 具象構文(文字列 → Expr)はパーサ規則で別建て
S式は抽象構文(AST)。ユーザーが書く `1+2+3` をこの Expr に落とすのが Layer1 の字句/構文部:
```scheme
(syntax
  (token NUM  (regex "[0-9]+") (mk Lit))
  (token PLUS (lit "+"))
  (rule  expr (left-assoc NUM PLUS Add)))   ; 1+2+3 => Add (Add 1 2) 3
```
> パーサ自体の正しさは証明義務に含めない(D8 の精神=部分関数許容)。
> 証明対象は「AST(Expr)→ コード」の意味保存のみ。字句解析は信頼境界の外の前処理。

### 1.3 小ステップ意味論 = 帰納的述語
左→右評価(コンパイル順と一致させるのが要点、§3 で効く):
```scheme
(inductive Step ((e Expr) (e' Expr)) Prop
  ; 計算規則: 両辺が値なら和に簡約
  (s-prim (forall ((a Nat) (b Nat))
            (Step (Add (Lit a) (Lit b)) (Lit (plus a b)))))
  ; 合同規則L: 左を先に簡約
  (s-cong-l (forall ((e1 Expr) (e1' Expr) (e2 Expr))
            (-> (Step e1 e1') (Step (Add e1 e2) (Add e1' e2)))))
  ; 合同規則R: 左が値になったら右を簡約
  (s-cong-r (forall ((a Nat) (e2 Expr) (e2' Expr))
            (-> (Step e2 e2') (Step (Add (Lit a) e2) (Add (Lit a) e2'))))))

(define (value? (e Expr)) Bool (match e ((Lit _) true) ((Add _ _) false)))
(define final?  value?)                       ; 最終状態 = Lit
(define (result (e Expr)) Nat (match e ((Lit n) n) (_ 0)))
```
例: `Add (Add 1 2) 3 ⟶ Add 3 3 ⟶ Lit 6`(s-cong-l→s-prim、s-prim)。

---

## 2. ターゲット — Layer0 へのコンパイル

スタックをメモリ上に実装する。レジスタ規約:
- `r0` = スタックポインタ sp(メモリアドレス。初期 100)
- 値は `M[sp]` に積む。push: `M[sp]=v; sp+=1` / pop: `sp-=1; v=M[sp]`

ニーモニック断片(R5 のテキストアセンブラで書ける範囲):
```
;; push n
  SET r1, n
  ST  r0, r1
  SET r2, 1
  ADD r0, r0, r2

;; addop (pop b, pop a, push a+b)
  SET r2, 1
  SUB r0, r0, r2     ; sp--
  LD  r3, r0         ; b
  SUB r0, r0, r2     ; sp--
  LD  r4, r0         ; a
  ADD r4, r4, r3     ; a+b
  ST  r0, r4
  ADD r0, r0, r2     ; sp++

;; finish (結果を出力)
  SET r2, 1
  SUB r0, r0, r2
  LD  r5, r0
  OUT r5
  HLT
```
**発見1: Layer0 の RISC 12命令(SET/ST/LD/ADD/SUB/OUT/HLT)で adder は過不足なくコンパイル可能。**
スタック専用命令を足す必要はない。命令セット設計(D4)は妥当。

### 2.1 コンパイラ = 継続渡し(CPS)で定義する(発見2)
素朴な `⟦Add e1 e2⟧ = ⟦e1⟧ ++ ⟦e2⟧ ++ addop` でも動くが、**証明には継続渡し形式が決定的に有利**。
コードの「現在位置」と「残りの処理」が項として明示され、§3 の match 関係が自然に書けるから。
```scheme
;; compile : Expr -> Code -> Code   (e を評価して結果を積む命令列 ++ k)
(define (compile (e Expr) (k Code)) Code
  (match e
    ((Lit n)     (push n k))                       ; push n :: k
    ((Add a b)   (compile a (compile b (addop k))))))

(define (emit (e Expr)) Code (compile e (finish)))  ; ⟦e⟧ = compile e finish
```

---

## 3. proof — match 関係と forward simulation

### 3.1 評価文脈で match を定義(発見3)
小ステップ同士を対応させる鍵は **評価文脈(evaluation context)**。
簡約途中の式 `e` は `e = E[r]`(E=既評価の殻、r=次に簡約される部分)に分解でき、
スタックには「E が左側で既に計算し終えた値」が積まれている。
```scheme
(inductive Ctx () Type
  (Hole  Ctx)                              ; []
  (CAddR (-> Expr Ctx Ctx))               ; Add([], e2)   左穴・右未評価
  (CAddL (-> Nat  Ctx Ctx)))              ; Add(Lit a, [])  左は値・右に穴
```
継続渡しコンパイル `compile` と評価文脈 `Ctx` は同型対応する
(`CAddR e2 ↦ compile [] (compile e2 (addop k))` …)。これが simulation の骨。

### 3.2 match 関係 ≈
```
s ≈ t  ⟺  ∃ E v⃗.  s = E[現在の簡約位置]
          ∧ t.pc  = (E に対応するコード位置)
          ∧ t.stk = (E が左に積み終えた値列 v⃗)
          ∧ t.M, t.sp が v⃗ と整合
```
形式版は `Match : Expr -> MachState -> Prop` を Ctx 上の構造帰納で定義する
(本文では定義の骨子まで。完全な帰納定義は実装フェーズで確定)。

### 3.3 証明する3定理(PROOF §2.2、部分関数版)
```scheme
(theorem cc-init   ; ∀ p code. emit p = code -> init_src p ≈ init_tgt code
  ...)
(theorem cc-step   ; ∀ s s' t. s ≈ t -> Step s s' -> ∃ t'. StepT+ t t' ∧ s' ≈ t'
  ...)
(theorem cc-final  ; ∀ s t. s ≈ t -> final? s -> ∃ t'. StepT* t t' ∧ final_tgt t' ∧ result s = out t'
  ...)
```

### 3.4 cc-step の証明スケッチ(ケース別 — カーネルに要る規則を逆算)
ソースの簡約規則ごとに場合分け(`Step` の**逆転/ケース分析**が要る):
| ソース規則 | 対応するマシン前進 | 証明に使う原理 |
|-----------|------------------|---------------|
| `s-prim` (Add(Lit a,Lit b)⟶Lit(a+b)) | `addop` 列(8命令)を実行 → スタックトップが a+b に | Layer0 実行の **計算(reduce)**、`plus` の等式 |
| `s-cong-l` | 内部の簡約が左部分コードの実行に対応 | 部分式に関する **構造帰納の帰納法仮説(IH)** |
| `s-cong-r` | 同上(右部分) | 同上 + 「左が値=スタックに1語ある」不変条件 |

**発見4: カーネル(公理2)が最低限備えるべきもの**が確定した:
1. 帰納型(`Expr`/`Ctx`/`Nat`/`Code`/`MachState`)とそのコンストラクタ
2. **構造帰納原理**(`Expr_rec`/`Ctx_rec`)— 自動生成が要る
3. 帰納的述語(`Step`/`StepT*`)と **ケース分析(逆転)規則**
4. 等式型 `=` と `refl`/`subst`/`cong`、`plus` 等の **β/ι 簡約による計算判定**
5. 依存関数・依存対(`forall`/`exists`)と `match`/再帰定義(停止性チェック付き)

---

## 4. Layer3 — ようやくプログラム

上記 `adder.lang` + `adder.compiler` + `adder.proof` がカーネルを通って初めて:
```
$ compiler-proof run --lang adder.lang --compiler adder.compiler \
                     --proof adder.proof  prog.cp
# prog.cp = "1+2+3"  →  6
```
カーネルが3定理を受理 → driver が `emit (parse "1+2+3")` を計算 → Layer0 VM で実行 → `OUT 6`。
証明が1つでも欠ければ「実行拒否」。

---

## 5. 設計フィードバックまとめ

- ✅ 命令セット(D4 の RISC12)は adder を過不足なくカバー。スタックはメモリで実装。
- ✅ 構文・意味論は CIC の帰納型/帰納的述語でそのまま表現でき、別 DSL 不要 → メタ言語は「CIC の S式記法」一本で閉じる(R4 を強化)。
- ✅ コンパイラは **継続渡し(CPS)** で定義すべき。評価文脈と同型対応し simulation が書ける。
- ✅ カーネルに必須の機能リストが確定(§3.4 発見4)→ `kernel/` 実装の要件定義になった。
- ⚠ **未解決の核心論点**: コンパイラ `⟦·⟧` を「CIC の全域関数」として書くのか、
  当初コンセプト通り「Layer0 命令列のプログラム」として書くのか。
  この例では証明しやすさから前者(CIC 関数)で書いた。後者を貫くと証明難度が跳ね上がる。
  → これは要判断(下記 §6)。

---

## 6. 浮上した核心論点 — コンパイラの“正体”

当初コンセプトは「コンパイラを**レジスタマシンの上に**定義する」だった。
だが P3(形式的証明)を選んだ結果、コンパイラは証明対象として **CIC の関数 ⟦·⟧** で
表すのが圧倒的に自然(構造帰納が効く)。両者は次のどれかで折り合う必要がある:

- **方式A(CIC関数)**: コンパイラは CIC の全域関数。処理系がそれを評価して Code を得て
  Layer0 で実行。"レジスタマシンの上" は「生成物が Layer0 で動く」意味に緩める。証明: 容易。
- **方式B(Layer0プログラム)**: コンパイラは Layer0 命令列。それが ⟦·⟧ を計算することも
  Layer0 意味論の上で証明。コンセプトに最も忠実。証明: 激烈に困難(命令列に構造帰納が効かない)。
- **方式C(二段ブートストラップ)**: まず CIC 関数 ⟦·⟧ を書いて証明(方式A)、
  さらに「その CIC 関数を Layer0 命令へコンパイルする検証済みコンパイラ」を別途与え、
  最終的に全コンパイラが Layer0 上で動く。CompCert 的な本格構成。最も野心的。

→ **決定: 方式C(二段ブートストラップ)を採用**(D9)。本例の ⟦·⟧_user(CIC関数, §2.1)は
方式C の「ユーザー段」そのもの。これを検証済みメタコンパイラ ⟦·⟧_meta が Layer0 へ落とし、
self-host で実機化する。詳細は **BOOTSTRAP.md**。
