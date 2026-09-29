# Affidavit

> 実行は権利ではない。証明カーネルが公証する宣誓である。

Affidavit には、プログラムを書くための言語がありません。使う人が自分で言語を持ち込み、
プログラムを1つ動かす前に、その言語について次の宣誓書(affidavit)を提出します。

1. **構文**(帰納型)
2. **意味**(spec)。機械を一切参照しない構造的インタプリタとして書く
3. 固定の RISC 機械への**コンパイラ**
4. コンパイル結果が**意味どおりに動く**ことの証明(すべてのプログラム・入力・ステップ数について)
5. 任意の Minsky 機械を自言語へ写す**翻訳**
6. その翻訳が**すべての Minsky 機械を再現する**ことの証明(= チューリング完全)

これが揃って初めて**プログラム**を受け付けます。証明は実行のたびにカーネルが検査し、
1つでも偽りがあれば何も動きません。英語の説明は [remarks.markdown](remarks.markdown)。

同梱の言語は **Notary**(変数・配列・四則演算・goto・バイト入出力)。宣誓書は S 式 1,771 行、
定理 47 本で、FizzBuzz、エラトステネスの篩、Brainfuck インタプリタが書けます。

## 使い方

```sh
cargo build --release
B=target/release/affidavit
$B lang/notary.lang.af examples/hello.prog.af < /dev/null        # Hello, world!
$B lang/notary.lang.af examples/fizzbuzz.prog.af < /dev/null     # FizzBuzz
printf 27 | $B lang/notary.lang.af examples/digitsum.prog.af     # 9
printf 27 | $B examples/perjury.lang.af examples/digitsum.prog.af   # REJECTED(偽証)
$B verify lang/notary.lang.af examples/hello.prog.af             # 6 予約語と検査済み定理の一覧
```

`just demo` で全デモ、`just test` でテスト、`just zip` で応募用の `entry.zip` を作ります。

## 予約語の契約

ランナーは、読み込んだファイルが次の 6 語をこの型で定義していなければ実行しません
(`src/contract.rs`)。

| 語 | 型 |
|---|---|
| `main` | `Src`(= `compiler` の定義域) |
| `spec` | `Nat → Src → List → Obs`(fuel・プログラム・入力 ↦ 出力テープと停止) |
| `compiler` | `Src → RProg`(固定の RISC 機械) |
| `embed` | `CP → Src`(固定の Minsky 機械) |
| `satisfaction` | `Sat Src compiler spec steps`(`steps` は作者が選ぶ) |
| `complete` | `Complete Src embed spec fuel`(`fuel` は作者が選ぶ) |

- **`Sat`**(`lang/machine.lang`): ∀ n p 入力. コンパイル結果を `steps n p 入力` ステップ走らせた観測
  (出力テープと停止)= `spec n p 入力`、かつ `n ≤ steps n p 入力`。進行条件があるので、機械が停止すれば
  ソースも同じ出力で停止し、停止しない場合も途中の出力は常にソースの出力の接頭辞になる。
- **`Complete`**(`lang/minsky.lang`): ∀ Minsky プログラム(A を出力する命令つき)∀ n. `embed` した
  プログラムを `spec` で走らせると、Minsky 機械を全 0 から n 歩走らせたのと同じ出力・停止になる。
- ユーザーファイルでは `axiom` 宣言と既存名の再定義を禁止(`src/sexp.rs` の `load_user_str`)。
- `spec` の δ 閉包が機械層(`machine.lang` / `machine_lemmas.lang` の名前)と `compiler` に触れたら拒否。

## Notary の証明の構成(`lang/notary.lang.af`)

| 節 | 内容 |
|---|---|
| ①〜③ | 構文・意味・コンパイラ(文ごとに可変長ブロック、式は一時レジスタ、ジャンプ先は番地表) |
| ④ 式の補題 | `ecode_run`(式コードの構造的実行)、`eregs_val`(値)、`eregs_pres`(下位レジスタ不変) |
| ⑤ 番地 | `loc`: 文 l のブロックはコンパイル結果の番地 `addr p l` に置かれている |
| ⑥ 1 文 | `step_set` … `step_store`: ブロックを `blen` ステップ走らせると状態の対応が保たれる |
| ⑦ satisfaction | `stepR` → `runR`(n 歩)+ `progress` → `sat_core` |
| ⑧⑨ complete | `sim_inc` / `sim_dec` / `sim_out` / `sim_hlt` → `simC` → `runC` → `complete_core` |

機械側の汎用補題は `lang/machine_lemmas.lang`(`bridge`: 番地 a に置かれた直線コードを
`run` で長さ分まわすと構造的実行 `srun` と一致、など)。

## 信頼の基盤

1. RISC 機械(`src/reg`、14 命令)。`lang/machine.lang` が 1 命令ずつ同じ意味を定義している。
   値が 2^63 を超えると VM はモデルの外に出ずにエラーで止まる。
2. 証明カーネル(`src/kernel`)。CIC の小さな断片。

## 構成

```
lang/std.lang            機械に依存しない標準ライブラリ(Bool, eqb, get/upd, div/mod, Obs, 算術補題)
lang/machine.lang        RISC 機械のカーネル内モデルと正準命題 Sat
lang/machine_lemmas.lang 機械の汎用補題(run_add, fetch_rapp_*, bridge, …)
lang/minsky.lang         Minsky 機械と正準命題 Complete
lang/notary.lang.af      同梱の言語 Notary と、その 6 契約の証明
examples/*.prog.af       Notary のプログラム
examples/perjury.lang.af 偽証の例(コンパイラの 1 語だけが違う)
src/                     カーネル・S 式ローダ・契約検査・VM・ランナー
tests/affidavit.rs       全デモ・各種拒否・spec と VM の一致
```
