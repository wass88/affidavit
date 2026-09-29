# Affidavit

> 実行は権利ではない。言語実装についての宣誓を、証明カーネルが検査して初めて許可される。

Affidavit は「証明済みの言語を一つ提供する」処理系ではない。作者が自分の言語を持ち込み、構文・意味・固定 RISC へのコンパイラ・コンパイラ正当性・固定 Minsky 機械の埋め込みを提出し、カーネル検査を通してから `main` を実行する枠組みである。

同梱の **Notary** は、変数、配列、四則演算、`goto`、バイト I/O を持つ言語である。仕様 `lang/notary.spec.af`(構文と意味)は 98 行、実装 `lang/notary.impl.af`(コンパイラ・Minsky の翻訳・証明)は 1,681 行で、カーネル検査される等式定理 47 本を含む。式を一時レジスタで評価し、文を可変長 RISC ブロックへ展開し、番地表でジャンプ先を解決するコンパイラを、機械から独立な意味論に対して証明する。

応募向けの英語説明は [remarks.markdown](remarks.markdown)。この README は実装・証明を追う開発者向けである。

## エソランとしての面白さ

多くのエソランはプログラムを書きにくくする。Affidavit は「プログラムを書く資格」を得にくくする。

- **書くための言語は、証明するまで存在しない。** 実行には「言語の仕様」「言語の実装」「プログラム」の3ファイルが要り、難しいのは前の2つである。
- **書類こそが本体。** 2桁の和を出すプログラムは Notary で8文。その8文を動かす資格を得るのに、98 行の仕様と 1,681 行の実装・証明(定理 47 本)が要る。読めないのはプログラムではなく、書く前に提出する宣誓書のほうである。
- **嘘は毎回見抜かれる。** コンパイラの1語だけを変え(引き算を足し算に)、証明はそのまま添えると、カーネルが偽りを見つけて何も動かさない。強制実行も警告止まりもない。
- **裁判官は選べない。** 機械・命題・チューリング完全性の基準は枠組みが固定する。公理も再定義も、意味から機械を覗き見ることも許されない。
- **それでも実用言語として動く。** Notary で FizzBuzz、エラトステネスの篩、配列を使った文字列反転、Brainfuck インタプリタが書ける。Brainfuck の Hello World が、コンパイラの正しさを証明済みの言語で書かれたインタプリタ上で、カーネルが命令単位でモデル化した機械の上で動く。
- **待つことも体験の一部。** 実行のたびに全証明を検査し直すので、FizzBuzz に数秒かかる。その数秒は、公証人が宣誓書を読み直している時間である。

## 実行・検証

Ubuntu 24.04 では current stable Rust を導入してから実行する。

```sh
cargo build --release
B=target/release/affidavit

$B lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af < /dev/null
$B lang/notary.spec.af lang/notary.impl.af examples/fizzbuzz.prog.af < /dev/null
printf '27' | $B lang/notary.spec.af lang/notary.impl.af examples/digitsum.prog.af
printf 'stressed' | $B lang/notary.spec.af lang/notary.impl.af examples/reverse.prog.af
printf 'notarized\n' | $B lang/notary.spec.af lang/notary.impl.af examples/cat.prog.af
printf '27' | $B lang/notary.spec.af examples/perjury.impl.af examples/digitsum.prog.af  # REJECTED

$B verify lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af
```

Docker では、Dockerfile の entrypoint はすでに `affidavit` である。

```sh
docker build -t affidavit .
docker run -i --rm affidavit lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af < /dev/null
printf '27' | docker run -i --rm affidavit lang/notary.spec.af lang/notary.impl.af examples/digitsum.prog.af
```

`just demo` は成功例と偽証拒否を、`just test` は `cargo test --release` を、`just zip` は匿名性検査後に `entry.zip` を作る。

stdin は `RIn` の入力テープに byte (`0..255`) として渡る。カーネル内の出力テープは新しい値が先頭の `List Nat`、実 VM の stdout は実行順で各語の下位 8 bit である。

## 6予約語と契約検査

`src/contract.rs` はまず `compiler : Src → RProg` から唯一の `Src` を取り出す。残りの5語はすべてこの `Src` を使い、型を定義的等価性 `conv` で検査する。

| 語 | 要件 |
|---|---|
| `main` | `Src`。従って `compiler` の定義域と必ず同じ。`Src`(構文)は仕様ファイルで定義する |
| `spec` | `Nat → Src → List → Obs`。fuel、プログラム、入力から出力テープと停止フラグを返す。仕様ファイルで定義する |
| `compiler` | `Src → RProg`。ターゲットはフレームワーク固定 |
| `embed` | `CP → Src`。基準 Minsky プログラムを自言語へ写す |
| `satisfaction` | 型の頭と4引数が `Sat Src compiler spec steps` に厳密一致 |
| `complete` | 型の頭と4引数が `Complete Src embed spec cfuel` に厳密一致 |

`load_user_str` はユーザーファイルの `axiom` を拒否し、定義・帰納型・構成子・再帰子を含む既存名の再定義も拒否する。したがって、作者は `Sat` や `run` を差し替えたり、無証明の仮定で宣誓を作ったりできない。

### `Sat`: 観測と進行を一つの等式で要求する

`lang/machine.lang` の正準命題は、作者の命題ではない。

```text
Sat Src comp sp steps :=
  ∀ n p inp.
    cert (robs (run (steps n p inp) (comp p) (rinit_in inp)))
         (leb n (steps n p inp))
    = cert (sp n p inp) true
```

`robs` は `Obs`、すなわち出力テープと停止フラグである。この `Cert` の等式は同時に次を要求する。

- コンパイル済み RISC を `steps n p inp` 回実行した観測が `spec n p inp` と一致する。
- `n ≤ steps n p inp`。作者が source fuel より少ない target step を選んで観測を隠せない。

後者により、VM が時刻 `T` まで停止しない場合でも、`n = T` を選べば source 側の対応観測は少なくとも `T` 回の target 実行後のものになる。RISC は出力を追記するだけなので、VM が stdout に出した有限列は、その source 観測を時系列順に直したものの接頭辞である。VM が停止した場合は、対応する source 観測も同じ出力・停止フラグになる。

### 仕様と実装を分けて読み込む

言語の仕様(構文と意味)と実装(コンパイラと証明)は別物なので、別ファイルに書き、別の環境で読み込む(`src/meta/loader.rs`)。

1. prelude + `std.lang`
2. 仕様ファイル `*.spec.af` — この時点で RISC 機械もコンパイラも存在しない
3. `machine.lang` / `machine_lemmas.lang` / `minsky.lang`(再定義禁止で読むので、仕様が機械の名前を先取りしていれば失敗する)
4. 実装ファイル `*.impl.af` とプログラムファイル

したがって意味は機械を参照しようがない。仮に `spec` を「`compiler` の出力を RISC で走らせたもの」と書こうとしても、仕様ファイルの時点ではそれらの名前が存在しない。契約検査は、`spec` と構文型 `Src` が仕様ファイルで定義されていることを確かめる。意味と機械の動きが一致することを実装側で示して、初めて宣誓が中身を持つ。

### `Complete`: 固定 Minsky 機械の観測を再現する

`lang/minsky.lang` の `CP` は2カウンタ Minsky 機械に `cout`（counter A を出力する）を加えた固定モデルである。初期状態 `cinit` は、A/B=0、PC=0、出力空、未停止である。

```text
Complete Prg emb sp cfuel :=
  ∀ p n.
    sp (cfuel p n) (emb p) nil = cobs (crun n p cinit)
```

すなわち任意の基準プログラムと任意の有限ステップ数について、埋め込んだ source program の出力列と停止フラグが一致する。初期データは Minsky プログラムへ符号化でき、`cout` が A を出力できるので、これが本プロジェクトの TC 主張の根拠である。

## Notary

Notary のプログラムは0始まりの文の列であり、ジャンプ先は文番号である。

| 文 | 意味 |
|---|---|
| `(sset v e)` | 変数 `v := e` |
| `(sstore a e)` | 配列セル `a := e` |
| `(sjz e l)` | `e = 0` なら文 `l` へ |
| `(sjmp l)` | 文 `l` へ |
| `(sgetc v)` | 次の入力 byte を `v` へ。EOF は 0 |
| `(sputc e)` | `e` を出力テープへ積む |
| `(shalt)` | 停止。文列の範囲外も停止 |

式は `(enum n)`、`(evar v)`、`(eload e)`、`(ebin op e1 e2)`。`op` は `oadd`、`osub`（切捨て減算）、`omul`、`odiv`、`omod` である。0除算の商は0、0除算の剰余は被除数。

```lisp
(def main Pg
  (pcons (sgetc 0)
  (pcons (sjz (evar 0) 4)
  (pcons (sputc (evar 0))
  (pcons (sjmp 0)
  (pcons shalt pnil))))))
```

## Notary の証明地図

Notary の意味 `spec` は `nrun` による fuel 付き source interpreter であり、RISC 名を参照しない。コンパイラは `ecode`（式）、`bcode`（一文）、`compAux`（全プログラム）に分かれる。

| 定理群 | 何を示すか |
|---|---|
| `exec_op` | `mkop` が Notary の五つの二項演算を RISC 一命令として正しく実行する |
| `ecode_run`, `eregs_val`, `eregs_pres` | 式コードの構造実行、結果値、一時レジスタより下の不変性 |
| `len_ecode`, `lenR_bcode`, `addr_cons`, `loc` | ブロック長と、文 `l` のコンパイル済み番地 `addr p l` |
| `lin_ecode`, `linblock` | 式・文ブロックが直線的で、任意 PC の `run` を block 実行として扱えること |
| `step_set`, `step_getc`, `step_putc`, `step_jmp`, `step_halt`, `step_jz`, `step_store` | 各 Notary 文を `blen` RISC ステップ走らせたときの source 一歩との対応 |
| `stepR`, `runR`, `progress`, `sat_core` | 一文対応を n ステップへ持ち上げ、`Sat` の観測と `n ≤ costN` を得る |
| `sim_inc`, `sim_dec`, `sim_out`, `sim_hlt` | `embed` された Minsky 各命令の Notary シミュレーション |
| `simC`, `runC`, `complete_core` | Minsky 一歩対応を n 歩へ持ち上げ、`Complete` を得る |

汎用の機械補題は `lang/machine_lemmas.lang` にある。特に `bridge` は、番地 `a` に置かれた直線 RISC 列をその長さだけ `run` した結果が構造的実行 `srun` と一致することを示す。Notary の可変長ブロックと絶対 PC をつなぐ要である。

## 信頼境界と実機境界

ここでいう論理的な信頼基盤は次の二つである。

1. `src/kernel/`: 帰納型、再帰子、等式除去、β/δ/ι簡約、型検査を持つ CIC の小断片。
2. `src/reg/`: 14命令 RISC VM。`lang/machine.lang` の `exec1` / `step1` と命令ごとに対応する。

`src/kernel/term.rs` は App ノードの自由変数上界を非公開 `Fv` としてキャッシュする。`mk_app` だけが App を生成し、`shift` / `subst` は上界が cutoff 以下の部分木を共有する。テストは20,000個の生成項について素朴な shift/subst と同じ結果になることを比較する。

カーネルの `Nat` は無制限だが VM word は非負 `i64` である。この差を黙って切り詰めないため、`src/reflect.rs` は RISC の即値、レジスタ番号、ジャンプ先が VM 型に収まらなければ実行を拒否する。実行中の加算・乗算が `i64` を超える場合は wrap せず `Overflow` で停止する。fuel 枯渇または Overflow で既に出た stdout は、完成した計算結果ではなく certified prefix として扱う。

## テストと応募物

```sh
cargo test --release
just test
just demo
just verify
just zip
```

現時点の release test は、kernel/loader の unit test 5本と end-to-end test 12本を通す。end-to-end test は Hello、FizzBuzz、篩、digit sum、reverse、cat、Brainfuck interpreter、Notary の6契約、偽の subtraction compiler の拒否、`axiom` の拒否、再定義の拒否、machine-dependent `spec` の拒否、kernel で評価した `spec` の観測を含む。

`just zip` は応募物のファイル全体(`authors.markdown` を除く)に作者を特定する情報が混入していないことを確認してから、応募物 `entry.zip` を生成する。作者情報は `authors.markdown` のみに置く。

## 構成

```text
lang/std.lang            Bool、Nat 算術、関数メモリ、Obs など機械非依存の基盤(Nat・List・Eq は prelude)
lang/machine.lang        RISC の kernel model と Sat
lang/machine_lemmas.lang RISC 実行の補題群
lang/minsky.lang         cout 付き2カウンタ Minsky と Complete
lang/notary.spec.af      Notary の仕様(構文と意味)
lang/notary.impl.af      Notary の実装(コンパイラ・翻訳・satisfaction / complete の証明)
examples/*.prog.af       Notary の実プログラム
examples/perjury.impl.af 仕様は正しいまま、実装の1語だけを誤コンパイルにした拒否例
src/meta/loader.rs       仕様 → 機械 → 実装の段階読み込み
src/contract.rs          6予約語の検査
src/sexp.rs              S式ローダ、axiom・再定義拒否
src/kernel/              証明カーネル
src/reg/                 実機 RISC VM
src/reflect.rs           kernel RProg を VM 命令列へ安全に反映
tests/affidavit.rs       end-to-end 検証
```
