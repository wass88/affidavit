# Affidavit

> レジスタマシンという唯一の公理の上に、自分で〈言語〉〈意味論〉〈コンパイラ〉を築き、
> その健全性を**形式的に証明して初めて**プログラムを動かせる難解プログラミング言語。
> (英語の概要は [remarks.markdown](remarks.markdown)。開発中の仮称は compiler-proof。)

普通の言語: `プログラムを書く → コンパイラが動く`
Affidavit: `言語を定義 → 意味論を定義 → コンパイラを築く → 正しさを証明 → やっと書ける`

難解さの核は **ブートストラップの強制** と **コンパイラ正当性の形式的証明**。

---

## 言語を書く人が書く6つ

1. **言語定義** — 構文を `inductive` で。
2. **意味(spec)** — 構造的インタプリタ(=仕様)を `_rec` で。ループは fuel(`Nat_rec`)。
3. **コンパイラ(compiler)** — 構文を **固定ターゲット `RProg`(公理1 の RISC)** へ落とす関数。コンパイル先は処理系が固定する(言語が自前ターゲットを発明することは許さない)。
4. **正当性証明(satisfaction)** — 命題は書かない。フレームワークが `spec`/`compiler` から正準命題 `Sat`(=「コンパイル後の RISC 実行 = 仕様」の ∀)を一意に決めるので、作者はその**証明だけ**を与える(`refl`/`cong`/`trans`)。
5. **完全性証明(complete)** — 命題は書かない。フレームワークが固定する基準 TC モデル(2カウンタ Minsky 機械)を予約語 `embed` で自言語へ翻訳し、正準述語 `Complete`(「∀ Minsky ステップを忠実に再現」)を作者は**証明だけ**で満たす。Minsky が TC(1967)ゆえ自言語も TC。
6. **プログラム本文(main)** — 定義した言語で書いた実プログラム(AST 型の `def`)。

→ 実行は処理系の責務(既定動作): `printf '<入力>' | affidavit lang/<言語>.lang.af examples/<プログラム>.prog.af`。処理系は **`(compiler main)` を `RProg` へ正規化し、実機 RISC VM(`src/reg`)で走らせる**。入力は stdin →`RIn`、出力は `ROut`→ stdout(ともにバイト)。雛形は **`lang/ram.lang.af`**(言語)と **`examples/digitsum.prog.af`**(「\d\d を読み取って和を出力する」を解く `main`)。

---

## 予約語と run の契約

処理系は言語に **6つの予約語** を要求する。これらが揃って(= カーネル型検査を通って)初めて
`run` できる。実行経路は `(compiler main)` を RISC VM で走らせる固定経路で、任意項は受け付けない(言語バイパスを封じる)。
**`satisfaction`/`complete` の命題は作者が自由に書くものではなく、フレームワーク(共有層 `risc.lang`)が
固定する**(基準 TC モデル Minsky 機械 `CP`・正準述語 `Sat`)。作者は翻訳と証明だけを与える ⇒ 空虚・捏造を排除。

| 予約語 | 役割 | チェック |
|--------|------|----------|
| `main` | 言語で書いたプログラム(AST)。実行 = `(compiler main)` を固定 RISC で走らせる | 存在 |
| `spec` | 陽な仕様(言語の意味そのもの) | 存在 |
| `compiler` | コンパイラ。**終域は固定ターゲット `RProg`(公理1 の RISC)** | 型の終域の頭が `RProg` |
| `embed` | 翻訳機。**フレームワーク固定の基準 TC モデル(2カウンタ Minsky 機械 `CP`、共有層 `risc.lang`)**を自言語のプログラムへ写す関数 | 型が `CP → <compiler の定義域>`(基準モデルは作者が偽造不能) |
| `satisfaction` | **satisfy(spec, compiler)** = 「`compiler` が `spec` を正しく実装」の証明 | 型が**正準命題 `Sat Src compiler spec`**(共有層 `risc.lang`)と**定義的に等しい**(`conv`)。命題は `spec`/`compiler` から一意に決まり、作者は証明だけを書く |
| `complete` | 完全性(TC)。**固定 Minsky を `embed` で自言語へ写し、各ステップを忠実に再現**できる ∀ 定理 | 型が**正準述語 `Complete Prg embed spec cost`**(共有層 `risc_bridge.lang`、= `∀ Minsky p s. spec(cost)(embed p)(cEnc s) のスナップショット = Minsky の 1 ステップ`)の形。頭が `Complete`、第1=自言語プログラム型・第2=`embed`・第3=`spec` を **`conv`(定義的等価)で厳密一致**(トークン包含ではない)。命題は `embed`/`spec` から一意に決まり作者は証明だけ |

```sh
# 既定 = 実行。6つの契約(予約語)をすべて満たさなければ拒否。
# 言語ファイル(spec/compiler/embed/satisfaction/complete)+ プログラムファイル(main)
printf '27' | affidavit lang/ram.lang.af examples/digitsum.prog.af   # → 9
affidavit lang/ram.lang.af examples/hello.prog.af < /dev/null       # → Hello, world!
printf '27' | affidavit examples/perjury.lang.af examples/digitsum.prog.af   # → REJECTED(偽証)
# 検証モード(実行しない): 各契約を ✓/✗ で報告
affidavit verify lang/ram.lang.af examples/digitsum.prog.af
#   ✓ main / ✓ spec / ✓ compiler / ✓ embed / ✓ satisfaction / ✓ complete  → may run
```

- I/O: stdin のバイト列が `RIn` の入力テープ(カーネルモデル `RState` の `inp`、VM の入力キューに忠実)、`ROut` の各語が 1 バイトとして stdout へ(入出力ともバイト)。
- ユーザーファイルは `axiom` 宣言と既存名の再定義を拒否される(公理で宣誓を代用したり、共有層の `Sat` を差し替えたりできない)。
- カーネルの `RSub` は monus(自然数の切り捨て減算)。実機 VM では専用命令 `Monus` に写す(旧来の `Sub` は符号付きのまま、ブートストラップ系が使う)。
- 基底は RISC が既定。prelude のみで足りる言語は `--prelude`(自動フォールバックはしない)。
- ロード=全 `def` の型検査なので、`satisfaction`/`complete` を書いていれば実行前に必ず検証される。
  「ロードが通った時点で証明は正しい」が成立する。

---

## 言語像(確定)

```
公理1: RISC レジスタマシン (約12命令)       ┐ TCB(処理系が固定で与える)
公理2: CIC 断片の証明カーネル + 簡約器        ┘ = この2つだけ信頼する
───────────────────────────────────────────
検証済みインフラ: メタコンパイラ ⟦·⟧_meta (CICₛ→Layer0, 正当性証明付き)
───────────────────────────────────────────
ユーザーが全部構築する(すべて S式 / 機械検査される):
  Layer1  小ステップ意味論 ⟶ₛ              (.lang)
  Layer2  コンパイラ ⟦·⟧_user (CICₛ 関数)   (.compiler)
  proof   match関係 ≈ + forward simulation 3定理  (.proof)
  Layer3  ユーザープログラム                (.cp)
```

`.proof` がカーネルの型検査を通って初めて実行が許可される(P3: 形式的証明)。
コンパイラは方式C(二段ブートストラップ)で最終的に **Layer0 上で動く**。

実装: Rust / 実行方式: インタプリタ。

---

## ドキュメント

| ファイル | 内容 |
|---------|------|
| [DESIGN.md](DESIGN.md) | 全体アーキテクチャ。4層 Proof Stack、Layer0 命令セット、ディレクトリ構成 |
| [PROOF.md](PROOF.md) | 証明レイヤー。公理2=証明カーネル、健全性定理(forward simulation)、CIC 断片 |
| [BOOTSTRAP.md](BOOTSTRAP.md) | 方式C(二段ブートストラップ)。self-host、無限後退の断ち方、実装ロードマップ |
| [EXAMPLE-adder.md](EXAMPLE-adder.md) | 通し例。adder を4層貫いて書き下した設計実証(S式の具体形・カーネル要件) |
| [DECISIONS.md](DECISIONS.md) | 確定事項の単一真実源(SSOT)。D1–D9 / R1–R6 |

新しく参加するなら **README → DECISIONS → EXAMPLE-adder → BOOTSTRAP** の順が早い。

---

## 実装ロードマップ(BOOTSTRAP §6)

| Phase | 作るもの | 完了条件 |
|-------|---------|---------|
| **P0** | `reg/`: Layer0 VM + アセンブラ | 手書き命令列が走り `OUT 6` |
| P1 | `kernel/`: CIC 断片の型検査 + 簡約 + 帰納原理 | 等式と構造帰納が型検査を通る |
| P2 | 方式A で adder: ⟦·⟧_user + 3定理 + driver 評価実行 | `1+2+3 → 6` が証明合格時のみ出る |
| P3 | ⟦·⟧_meta: CICₛ→Code を定義・証明 | adder コンパイラが機械語化されて動く |
| P4 | self-host ブートストラップ | `meta.layer0 = eval(meta meta)` 成功 = **完成** |

P2 までで「証明しないと動かない esolang」として遊べる。P4 がコンセプトの完全充足。

---

## 実装状況 — P0〜P8 すべて実装済み(全テスト緑)

| Phase | 実装 | テスト |
|-------|------|--------|
| P0 | `src/reg/` Layer0 VM + アセンブラ | `tests/p0_vm.rs`(5) |
| P1 | `src/kernel/` CIC 断片(項/簡約/帰納型+再帰子/型検査/組み込み Eq+J、帰納型は宇宙制約 + strict positivity を検査) | `tests/p1_kernel.rs`(6) |
| — | 健全性監査(TCB 再点検)+ 帰納型の宇宙制約の修正(R19。大きな帰納型を小宇宙へ置く穴を塞ぐ) | `tests/soundness.rs`(3) |
| — | 表現力実証: Brainfuck をメタ言語に実装(`lang/bf.lang`。8 命令 + fuel 駆動インタプリタ + **ソースを読み込む再帰下降パーサ**、反射実行を refl で確定)(R20) | `tests/bf.rs`(4) |
| — | **∀ コンパイラ適合**: ループ+メモリ言語 `imp` の前方シミュレーション証明(`lang/imp.lang`。陽な仕様 `aeval`/`seval`〔while 付き〕に対し `compileS_correct : ∀ fuel s m. Eq Mem (texec(compileS s))(seval s)` を funext なしでカーネル検査済み)(R21) | `tests/imp.rs`(3) |
| — | **陽な仕様の被覆検査**(メタ不変条件): 全言語が陽な仕様を持つ(コンパイラ言語=仕様+∀適合定理/インタプリタ言語 bf=操作的仕様 `run`)ことを、**定理型が仕様↔実装を橋渡しする形**で機械検査 + コーパス網羅性も固定(R22) | `tests/spec_coverage.rs`(3) |
| — | **esolang 体現**: 「\d\d を読み取って和を出力」問題を **1 ファイルで** 言語定義→コンパイラ→∀適合証明→実行まで完結(`lang/digitsum.lang`。`compile_correct`/`run_correct`/`digitSum_spec` をカーネル検査済み)(R23) | `tests/digitsum.rs`(2) |
| — | **チューリング完全性の証明書**: カウンタ機械(Minsky)シミュレータを 1 ファイルで実装(`lang/cm.lang`。構文 `Instr`/`Prog`・操作的意味論 `cstep`・実行器 `crun`・忠実性定理 `crun_unfold` をカーネル検査済み)。2 レジスタで TC(Minsky 1967)→ 本枠組みは TC(R24) | `tests/cm.rs`(2) |
| — | **カーネル RISC モデルの入力忠実化**: `RState` に入力テープ `inp:List` を追加し `RIn` を「先頭を読み tail で前進」に修正 = 実機 VM の入力キューに忠実(従来 `RIn` はレジスタに 0 を書くだけで不忠実だった)。calc→RISC の P8 証明スタック全体を rethread して緑に保つ(R26) | `tests/p8_risc.rs`(7) |
| — | **ram: レジスタファイル RAM(I/O+算術+分岐)→ 公理1 RISC を 1:1 コンパイル**(完成・cmrisc を置換): 命令を RISC へ 1:1 翻訳して番地を完全整列させ、**`satisfaction : ∀ fuel p s. run fuel (agen p) s = arun fuel p s`**(コンパイラ=仕様)を逐次1対1+fetch可換+fuel帰納でカーネル検査済み。`digitsum` で「\d\d の和」を実 VM(stdin→`RIn`、`ROut`→stdout)で実行。**`complete` は 2カウンタ Minsky 機械(Minsky 1967 の最小 TC モデル)を ram へ翻訳 `c2r` して実際に走らせ計算を再現**(各命令の実行の正しさ `step_inc`/`step_dec_z`/`step_dec_nz`/`step_hlt` を ∀ で、番地補題 `afetch0`/`afetch1` 付きでカーネル検査)= ram は TC(R27) | `tests/ram.rs`(6) |
| P2 | `src/meta/`(prelude+adder)/`src/proof/`/`src/driver.rs` | `tests/p2_adder.rs`(3) |
| P3 | `src/metacc/`(repr/codegen) スタック命令→実機 RISC | `tests/p3_metacc.rs`(2) |
| P4 | `src/metacc/bootstrap.rs` Layer0 上で動くメタコンパイラ | `tests/p4_selfhost.rs`(2) |
| **P5** | `src/sexp.rs` S 式ローダ + `src/meta/loader.rs` + `lang/adder.*` | `tests/p5_loader.rs`(5) |
| **P6** | `lang/smallstep.lang` small-step 意味論 + forward simulation 証明 | `tests/p6_smallstep.rs`(2) |
| **P7** | `lang/calc.*`(+ と *)パイプライン汎用化を全層に通す | `tests/p7_calc.rs`(3) |
| **P8** | `lang/arith.lang`+`lang/risc.lang` Layer0 RISC のカーネル内形式化 + in-kernel codegen + ∀ forward sim 骨格補題(段1)+核(段2)+完成(段3: `risc_fwd_sim`)+忠実機械 run への橋渡し(`run_fwd_sim`) | `tests/p8_risc.rs`(7) |

実装で確定した設計調整は DECISIONS.md の R7–R25。

### 言語をファイルから書く(P5: S 式ローダ)

ユーザー成果物はすべて S 式で書ける。同梱例は `lang/` にある。

```
lang/adder.lang      ; 構文 Expr と意味論 eval
lang/adder.compiler  ; コンパイラ compile : Expr → ICode
lang/adder.proof     ; 証明 L0 / compiler_correct / forward_sim
lang/calc.*          ; adder を * まで拡張した言語(P7)
```

```sh
# S 式ソースを読み、固定ゴールの証明を検査して初めて実行
cargo run -- load lang/adder.lang lang/adder.compiler lang/adder.proof -- 1+2+3   # → 6
cargo run -- load lang/calc.lang  lang/calc.compiler  lang/calc.proof  -- 1+2*3   # → 7
# 誤コンパイラを渡すと証明 L0 が型検査を通らず rejected
cargo run -- load lang/adder.lang lang/adder_bogus.compiler lang/adder.proof -- 1+2+3
```

### ビルドと実行

CLI の既定環境は calc(adder の上位互換。`+` と `*`、`*` が優先)。

```sh
cargo test                       # 全 Phase のテスト(67)
cargo run -- run 1+2*3           # 証明済み言語を CIC 評価で実行 → 7
cargo run -- native 2*3+4*5      # メタコンパイラ経由で実機 Layer0 VM 上で実行 → [26]
cargo run -- bootstrap 9*9       # Layer0 上で動くメタコンパイラで機械語化して実行 → [81]
cargo run -- risc 2*3+4*5        # カーネル内 codegen(rgen)の出力を実機 VM で実行 → [26]
cargo run -- asm <file.s>        # 生 Layer0 アセンブリを実行

# === 既定動作 = (compiler main) を RProg へ正規化し実機 RISC VM で実行(stdin→RIn / ROut→stdout)===
# run の要件 = 予約語6つの契約をすべて満たすこと:
#   main / spec / compiler(終域 RProg 固定)/ embed / satisfaction(=Sat(spec,compiler)) / complete(=Complete(embed,spec))
printf '27' | cargo run -- lang/ram.lang.af examples/digitsum.prog.af   # → 9(6契約をすべて満たすので実行)
cargo run -- verify lang/ram.lang.af examples/digitsum.prog.af          # → 6契約を ✓/✗ 報告
# `run`/`load`/`native`/`bootstrap`/`risc` は固定ゴールの証明検査つき検証モード(オプション)
```

`run`/`load` は「コンパイラ正当性 `∀e. run ⟦e⟧ = eval e` の証明がカーネルを通って初めて」実行される。
誤ったコンパイラや偽の証明、証明欠如はすべて実行拒否される。

### small-step 操作的意味論(P6)

`lang/smallstep.lang` がスタックマシンを 1 命令ずつ進める small-step 機械
(`Config`/`step`/`nsteps`)を定義し、big-step `run'` との一致 `sstep_run` を構造帰納で証明。
これを使い各言語が **forward simulation**
`∀e. nsteps (codelen ⟦e⟧) (conf ⟦e⟧ nil) = conf inil [eval e]`(コンパイル結果を
codelen ステップ走らせると最終設定で値に到達)を証明する。

### Layer0 RISC のカーネル内形式化(P8)

`lang/risc.lang` が実機 ISA(`src/reg/isa.rs`)と codegen(`src/metacc/codegen.rs`)を
CIC 内に忠実再現する: 命令 `RI`・状態 `RState`(Nat→Nat のレジスタ/メモリ)・`fetch`/`exec1`/
`step1`/fuel 付き `run`・カーネル内 codegen `rgen`。検証は二経路:

- **カーネル内実行**を refl で証明: `risc_certifies_lit : Eq Nat (rrun 10 ⟦Lit 7⟧) 7`。
  Layer0 の実行を Layer2 の論理(CIC カーネル)が評価で確かめる。
- **in-kernel codegen の実機検証**: `rgen` の出力を実機 P0 VM で走らせ、多数入力で値一致
  (`cargo run -- risc <prog>` / `tests/p8_risc.rs`)。

基盤の `lang/arith.lang` は Bool/eqb/関数メモリ(get/upd)と ∀証明 `eqb_refl`/`get_upd_same`。

### ∀ 形 RISC forward simulation への方針と骨格補題(段1)

「最後まで行く」=任意 e の RISC レベル forward simulation を信頼境界内(CIC)の定理にすること。
壁を二つに分離した:

- **壁1(本質)**: `RState` のメモリ/レジスタは `Nat→Nat`。状態同士を `Eq RState` で等値証明するには
  関数外延性(funext)が要るがカーネルに無い。→ **回避方針**: 最終ゴールを観測値
  `Eq Nat (rrun … (compile e)) (eval e)` とし、不変量も `get mem addr = value` の Nat 等式で表す
  (特定セルだけ読むので funext 不要)。
- **壁2(規模)**: fuel + 絶対 pc の `run` を `rapp` 上で分解する pc 連接補題群。funext 不要の構造帰納。

`lang/risc_lemmas.lang` が funext を踏まない ∀ 骨格補題(∀ 証明の背骨)をカーネル検査済み:

- `lenR` — プログラム長(pc 算術の基準)
- `run_add` — fuel 加法性 `run (a+b) p s = run b p (run a p s)`(Nat 帰納)
- `fetch_rapp_hi` — **pc 連接補題の核** `fetch (rapp a b) (lenR a + k) = fetch b k`(RProg 構造帰納)
- `get_upd_other` — 非書込みセル不変 `eqb a b = false → get (upd M a v) b = M b`

#### 段2:∀ forward simulation の核を完成

絶対 pc + fuel の `run` を `rapp` 上で分解する痛みを避け、calc の codegen が**ジャンプ皆無=直線
コード**であることを利用して、命令列を左から畳む構造的実行器 `srun` を導入。∀ 証明の数学的核を
すべてカーネル検査済みで証明した(`risc_sim.lang`/`risc_frame.lang`/`risc_simlem.lang`/`natcmp.lang`):

- `srun_app` — **合成補題** `srun (rapp a b) s = srun b (srun a s)`(構造帰納一撃、funext 不要)
- `stkmem` / `stkmem_frame` — **メモリ–スタック不変量**(`get mem addr = value` の Bool 連言)と
  **frame 補題**(スタック領域より上への書込みは不変量を保つ)
- 算術梯子 `leb`/`lt`/`lt_to_neq`/`plus_1r`/`eqb_eq`/`absurdB`(Bool 大除去)/`and_elim`/`lt_pred_self`
- `sim_push` / `sim_addop` / `sim_mulop` — **全命令の単一命令 forward simulation**。カーネルが各
  スニペット(push=4 命令、addop/mulop=8 命令)の `srun` を記号実行し、忠実なレジスタ/メモリ機械
  上で不変量保存を検証。**= ∀ 証明の帰納ステップの中身を全命令で完成**。

これでドキュメントが「将来枠」としていた『メモリ–スタック不変量 + pc 連接補題』の実体が揃った。

#### 段3:∀ forward simulation を完成(トップレベル定理)

段2 の核を Expr 構造帰納で縫合し、**トップレベル定理をカーネル検査済みで証明**した
(`lang/risc_assemble.lang`):

```
risc_fwd_sim : ∀e. Eq List (rout (srun (rgen (compile e)) rinit)) (cons (eval e) nil)
```

**任意の式 e について、コンパイル済みプログラム(prelude+body+finish)を構造的 RISC 機械で
初期状態から走らせると、出力テープがちょうど `[eval e]` になる** — を信頼境界内(CIC)の定理に。

- `rstate_eta` — RState の η(単一構成子の再帰子で証明)。命令 sim を任意状態へ持ち上げる
- `rapp_assoc` / `rbody_iapp` / `srun_rbody_iapp` — `srun(rbody(compile e))` を命令単位へ分解
- `sp_body` — reg0 はちょうど +1(Expr 帰納)。深さ条件を相殺
- **`sim_body`** — ★body レベル ∀ forward simulation。`sim_push`/`sim_addop`/`sim_mulop` を
  Expr 構造帰納で縫合し、不変量が `cons (eval e) stk` で保たれることを証明
- `rout_body`(body は出力しない)/ `rout_finish`(finish が結果を pop して出力)

= **残課題2 後半の中核「任意 e の ∀ 形 RISC レベル forward simulation」を達成**(構造的実行器
`srun` に対して)。`srun` は pc 機械 `run` と同一の ISA 命令意味 `exec1` を用い、コンパイラが出す
ジャンプ皆無コードに対して忠実。

#### 橋渡し:忠実な pc 機械 `run` への格上げ

`risc_fwd_sim`(srun)を、絶対 pc + fuel の**忠実機械 `run`**(refl デモ・実機検証で使う変種)へ
格上げした(`lang/risc_bridge.lang`):

```
run_fwd_sim : ∀e. Eq List (rout (run (lenR (linpart (compile e))) (rgen (compile e)) rinit)) (cons (eval e) nil)
```

核は **pc シフト双模倣 `bridge`**: 直線プログラムについて、接頭辞 `pre` を消費した状態(pc=lenR pre)
から `run` を lenR p ステップ回すと `srun p` と一致する。RProg 構造帰納で各ステップ `pre`→`pre++[i]`
拡張し、`fetch_rapp_at0`・`exec1_pc`/`exec1_hlt`(直線命令 12 構成子の場合分け)・`rapp_assoc`/
`lenR_rapp`/`plus_1r`/`rstate_eta` で帰納法の仮定へ接続。`linear_body`(コンパイル本体は直線的)・
`rgen_eq`(rgen = linpart ++ [RHlt])で rgen の直線部に適用し、末尾 RHlt は出力を変えない
(`rout_sstep_hlt`)ので `risc_fwd_sim` と接続。

さらに**完全版 `run_fwd_sim_halt`** を証明 — fuel = `lenR (rgen)`(全長、停止状態まで):

```
run_fwd_sim_halt : ∀e. Eq List (rout (run (lenR (rgen (compile e))) (rgen (compile e)) rinit)) (cons (eval e) nil)
```

追加部品 `plus_n_O`/`plus_n_S`・`sstep_pc`/`srun_pc`(直線 srun は pc を `lenR` だけ進める)・
`lenR_rgen_eq`・`step1_out_rhlt`(fetch=RHlt なら step1 は出力不変)・`run_add`+`plus_1r` で末尾 RHlt
1 ステップを処理。

**= ∀ RISC forward simulation が、忠実な pc 機械 `run` に対して停止まで含めて信頼境界内(CIC)の定理として完全成立。**

### 残課題(将来枠 — 正直なスコープ)

P5–P8 で残課題2 を深掘りし、**∀ RISC forward simulation を忠実機械 `run` 上で停止まで達成**(段1 骨格→
段2 核→段3 完成→橋渡し→完全版)。完全達成に至らない以下は研究規模:

- **汎用 CICₛ→Layer0 コンパイラ**と、その**形式的**メタ正当性証明(残課題2前半)。任意の CICₛ 関数を
  対象とする一般コンパイラ+カーネル内メタ証明は未(研究規模)。
- 反射的実行は共有なし正規化器のコストで小入力に限られる(正規化器の最適化も将来枠)。
