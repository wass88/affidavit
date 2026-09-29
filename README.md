# Affidavit

> 何ひとつ信用では動かない。プログラムは、課題をすべての入力について解くことを証明しなければならない。そのプログラムを書く言語は、それより先に、自分のコンパイラが嘘をつかないことを証明しなければならない。

応募向けの英語説明は [remarks.markdown](remarks.markdown)。以下のアピールはその和訳で、後半は実装と証明を追う開発者向けである。

## 1. ゴルフの判定器にはテストケースしか見えない

コードゴルフの大会では、判定器が各提出を数個のテストケースで走らせ、通ったもののうち最も短いものが勝つ。だから勝ち筋は、テストケースが求めることだけをして、それ以上何もしないことになる。期待出力を埋め込む。判定器がたまたま使う長さの入力だけを扱う。テストが見る最後のバイトで止まる。どれも不正ではない。それがルールなのだ。判定器が問えるのは「このケースは通ったか」の一問だけで、その問いへの最短の答えは、誰かが意図したプログラムであることはまずない。

## 2. 本当に言いたいのは性質である

課題は、はじめから「この 5 ケース」ではなかった。「入力をソートせよ」の意味は、*すべての入力について*、出力が昇順で、入力と同じ値を同じ回数ずつ含むことである。テストケースはこの一文の標本にすぎない。判定器がこの一文そのものを検査できれば、ハックは消える。先頭 8 バイトしかソートしないプログラムには、すべての入力についての証明は書けない。

だから Affidavit では、課題をこの一文として、命題として書く。解答は、プログラムと、その命題の証明の組である。

```lisp
; tasks/sort.task.af
(def task (-> List (-> Obs Type0))
  (lambda ((inp List) (o Obs))
    (-> (Eq Bool (bytes inp) true)                               ; 1..255 のバイトからなるすべての入力で
      (both (Eq Bool (oHalted o) true)                          ; プログラムは止まり
        (both (Eq Bool (sorted (rev (oOut o))) true)            ; 出力は昇順で
              (forall (x Nat) (Eq Nat (count x (rev (oOut o))) (count x inp))))))))  ; どの値も入力と同じ回数だけ現れる
```

課題は答えもアルゴリズムも名指ししない。どの言語、どのアルゴリズムで答えてもよい。

## 3. プログラムの性質は、その言語の性質である

「このプログラムはソートする」の証明は、プログラムが何を*意味する*かについての証明であり、それを決めるのは言語である。しかもプログラムは書かれたとおりには走らない。コンパイラが機械語に変え、機械がそれを走らせる。コンパイラが間違っていれば、証明は決して走らないプログラムについてのものになる。ゴルフ言語はたいてい、バグも含めて実装そのものが定義なので、何かを証明する相手がそもそもない。

だから判定器は、言語にも宣誓を求めなければならない。プログラムが何を意味するかを述べ、判定器が固定した機械へコンパイルし、コンパイル結果が意味どおりに動くことを証明せよ、と。

## 4. 二つの宣誓を、毎回検査する

それが Affidavit である。実行のたびに二つの宣誓が要り、小さな証明カーネルが毎回その両方を検査する。

**言語の宣誓。** プログラムを書くための決まった言語はなく、自分の言語を持ち込む。その仕様(構文と意味)は機械がまだ存在しないうちに読み込まれるので、意味は機械を覗き見できない。続いて、固定された 14 命令の RISC 機械へのコンパイラ、コンパイル結果の出力と停止が意味どおりであることの証明(`satisfaction`)、その言語があらゆる Minsky 機械を模倣できる、つまりチューリング完全であることの証明(`complete`)を出す。

**プログラムの宣誓。** 課題ファイルには命題を書き、どの言語よりも先に読み込まれる。解答には、プログラムと、その命題がすべての入力で成り立つことの証明を書く。カーネルは二つの宣誓を合わせて、ゴルファーが本当に求められていた命題を導く。コンパイル結果を機械で走らせると、課題を満たす。

判定器は、どちらの嘘も拒否する。

```sh
affidavit task tasks/sort.task.af lang/codicil tasks/sort.codicil.af      # SOLVED(すべての入力で)
affidavit task tasks/echo.task.af lang/notary  tasks/echo_hack.notary.af  # REJECTED
printf 27 | affidavit lang/notary/spec.af examples/perjury.impl.af lang/notary/proof.af examples/digitsum.prog.af  # REJECTED
```

`echo_hack` はゴルファーのプログラムである。先頭 8 バイトしか写さないので、`hello` も `abc` も空入力も通る。証明には正しい解答の証明を一字一句写してある。カーネルは、ループ不変条件がこのプログラムでは偽であることを見つけて拒否する。`perjury` は嘘をつく言語である。Notary のコンパイラの 1 語だけを変え(引き算を足し算にコンパイルする)、Notary 自身の証明を添えている。カーネルは偽の補題を見つけ、何も走らせない。

## 5. その結果できあがるもの

判定器の要求を真に受けると、エソランができあがる。

- **プログラムを書くための言語は、証明するまで存在しない。** 実行で難しいのは、プログラムではなく言語のほうである。
- **書類こそがプログラムである。** 2 桁の数字の和を出力するのに、Notary では 8 文で足りる。それを走らせる権利を得るには、98 行の仕様と 117 行のコンパイラと 1,569 行の証明が要る。Affidavit で読めないのはプログラムではない。書くことを許される前に提出する宣誓書のほうだ。
- **言語は互いの宣誓の上に宣誓する。** 同梱の二つめの言語 Codicil は、ブロックと `when` と `while` を持つが、機械へのコンパイラを持たない。自分を Notary へ翻訳し、Notary を丸ごと取り込み、Notary の宣誓を引用して自分の宣誓を組み立てる。(codicil は、すでに効力を持つ遺言に付け加える追加条項のこと。)
- **解答は証明である。** 同梱の Codicil の計数ソートは、プログラムが約 20 行、三つの条件をすべての入力で満たすことの証明が 1,000 行である。入力で与えた n までの FizzBuzz は、ループについての帰納法で、すべての n について証明してある。
- **裁判官は選べない。** 機械、命題、チューリング完全性の基準、課題は、あなたのファイルが読まれる前に固定されている。公理も再定義も許されない。
- **それでも本物のプログラミング言語である。** FizzBuzz、素数の篩、文字列の反転、Brainfuck インタプリタが動く。Brainfuck の Hello World は、コンパイラの正しさが証明された言語で書かれたインタプリタの上で動く。
- **待つことも体験の一部である。** 実行のたびにすべての証明を検査し直す。Codicil の FizzBuzz を走らせるのは 1 秒もかからないが、その宣誓書を読み直すのに 10 秒ほどかかる。

同梱の課題はほかに、echo と sum(Notary、echo は Codicil でも)、入力なしと入力ありの FizzBuzz、そして上のソートがある。

## 実行・検証

Ubuntu 24.04 では current stable Rust を導入してから実行する。

```sh
cargo build --release
B=target/release/affidavit

$B lang/notary examples/hello.prog.af < /dev/null
$B lang/notary examples/fizzbuzz.prog.af < /dev/null
printf 27 | $B lang/notary examples/digitsum.prog.af
printf stressed | $B lang/notary examples/reverse.prog.af
$B lang/codicil examples/fizzbuzz.codicil.af < /dev/null
$B lang/codicil examples/primes.codicil.af < /dev/null
printf 27 | $B lang/notary/spec.af examples/perjury.impl.af lang/notary/proof.af examples/digitsum.prog.af  # REJECTED

$B verify lang/codicil
$B task tasks/sum.task.af lang/notary tasks/sum.notary.af
$B task tasks/fizzbuzz.task.af lang/notary tasks/fizzbuzz.notary.af
$B task tasks/fizzbuzz_n.task.af lang/codicil tasks/fizzbuzz_n.codicil.af   # 入力 n まで、すべての n で
$B task tasks/sort.task.af lang/codicil tasks/sort.codicil.af               # ソート: 性質として
printf sorting | $B lang/codicil examples/sort.codicil.af                    # ginorst
printf '\017' | $B lang/codicil examples/fizzbuzz_n.codicil.af
```

Docker では、Dockerfile の entrypoint がすでに `affidavit` である。

```sh
docker build -t affidavit .
docker run -i --rm affidavit lang/notary examples/hello.prog.af < /dev/null
docker run -i --rm affidavit task tasks/echo.task.af lang/notary tasks/echo.notary.af
```

| コマンド | すること |
|---|---|
| `affidavit <言語> <プログラム>` | 言語の宣誓を検査し、`main` をコンパイルして RISC VM で走らせる |
| `affidavit verify <言語> [ファイル…]` | 予約語ごとに検査結果を報告する(実行しない) |
| `affidavit task <課題> <言語> <解答>` | 二つの宣誓と、導かれる実機上の定理を検査する |
| `affidavit eval <言語> [ファイル…] -- '<項>'` | 開発用。項を正規化して表示する |

`<言語>` は `spec.af`・`impl.af`・`proof.af` を入れたディレクトリか、その 3 ファイルを順に並べたもの。stdin は `RIn` の入力テープに byte として渡る。カーネル内の出力テープは新しい値が先頭の `List Nat`、VM の stdout は実行順で各語の下位 8 bit である。

`just demo` は成功例と偽証の拒否を、`just task` は課題の検査を、`just test` は `cargo test --release` を、`just zip` は匿名性を確かめてから `entry.zip` を作る。

## 読み込みの順番がそのまま規則になる

ファイルは段階ごとに読み込み、前の段階から後の段階は見えない(`src/meta/loader.rs`)。

1. 標準ライブラリ `lang/std.lang`: 数、リスト、観測の型 `Obs`
2. 課題ファイル(task モードのみ): 性質。言語も機械もまだ存在しない
3. 言語の `spec.af`: 構文と意味。RISC 機械もコンパイラもまだ存在しないので、意味はそれらを参照しようがない
4. 固定の機械 `machine.lang`・`machine_lemmas.lang`、固定の Minsky 機械 `minsky.lang`、固定の命題 `Sat`・`Complete`・`Solves`(`task.lang`)
5. 言語の `impl.af`(コンパイラ)と `proof.af`(宣誓)、続いてプログラムまたは解答

標準ライブラリ以降はすべて同じ規則で読む。公理は禁止、既存の名前の再定義も禁止(定義・帰納型・構成子・再帰子のすべて)。仕様が機械の名前を先取りすれば機械の読み込みが失敗し、解答が `task` を定義し直そうとすれば拒否される。

段階 5 のファイルは `(import "../notary" notary)` で、宣誓済みの別の言語を取り込める。取り込んだ言語の spec・impl・proof がすべて読み込まれ、定義された名前はすべて `notary.` 付きになる(`notary.compiler`、`notary.satisfaction` …)。取り込み先の予約語とは衝突しない。

## 宣誓の中身

### 言語: 6 予約語

`src/contract.rs` はまず `compiler : Src → RProg` から `Src` を取り出し、残りをこの `Src` で検査する。型は名前ではなく定義的等価性 `conv` で比べる。

| 語 | 要件 |
|---|---|
| `main` | `Src`。`Src`(構文)は仕様ファイルで定義する |
| `spec` | `Nat → Src → List → Obs`。fuel、プログラム、入力から出力テープと停止フラグ。仕様ファイルで定義する |
| `compiler` | `Src → RProg`。ターゲットは枠組みが固定 |
| `embed` | `CP → Src`。固定の Minsky プログラムを自言語へ写す |
| `satisfaction` | 型が `Sat Src compiler spec steps` に厳密一致 |
| `complete` | 型が `Complete Src embed spec cfuel` に厳密一致 |

`Sat`(`lang/machine.lang`)は作者の命題ではない。

```text
Sat Src comp sp steps :=
  ∀ n p inp.
    cert (robs (run (steps n p inp) (comp p) (rinit_in inp))) (leb n (steps n p inp))
    = cert (sp n p inp) true
```

コンパイル済み RISC を `steps n p inp` 回実行した観測が `spec n p inp` と一致し、かつ `n ≤ steps n p inp` である。後者があるので、作者は少ない target 歩数を選んで観測を隠せない。VM が時刻 `T` まで停止しなくても、`n = T` を選べば、VM がそこまでに出した出力は source の観測の接頭辞になる。VM が停止すれば、対応する source の観測も同じ出力と停止フラグを持つ。

`Complete`(`lang/minsky.lang`)は、2 カウンタ Minsky 機械に `cout`(カウンタ A を出力)を加えた固定モデルを使う。

```text
Complete Prg emb sp cfuel := ∀ p n. sp (cfuel p n) (emb p) nil = cobs (crun n p cinit)
```

任意の Minsky プログラムと任意の歩数について、自言語の意味の上で出力と停止を再現する。これがチューリング完全性の根拠である。

### プログラム: 2 予約語

| 語 | 要件 |
|---|---|
| `task` | `List → Obs → Type0`。問題そのもの(入力と観測についての命題)。課題ファイルで定義する |
| `solution` | 型が `Solves Src spec main task fuel` に厳密一致 |

`Solves`(`lang/task.lang`)は課題を包む外枠だけで、`∀ inp. task inp (spec (fuel inp) main inp)`。fuel は「そこにたどり着く」ことの作者の証人である。検査器はさらに `machine_solves` を `satisfaction` と `solution` に適用した項を型検査し、`∀ inp. task inp (実機を steps (fuel inp) main inp 歩走らせた観測)` を得る。task は観測 1 つについての命題なので、どんな命題でも `Sat` の観測の等式で書き換えて運べる。

## 同梱の言語

### Notary: goto を RISC へ

Notary は変数、配列、四則演算、番号付きの文と goto、バイト I/O を持つ。

| 文 | 意味 |
|---|---|
| `(sset v e)` | 変数 `v := e` |
| `(sstore a e)` | 変数番号 `a := e`(配列) |
| `(sjz e l)` | `e = 0` なら文 `l` へ |
| `(sjmp l)` | 文 `l` へ |
| `(sgetc v)` | 次の入力 byte を `v` へ。入力の終わりは 0 |
| `(sputc e)` | `e` を出力 |
| `(shalt)` | 停止。範囲外の文番号も停止 |

式は `(enum n)`、`(evar v)`、`(eload e)`、`(ebin op e1 e2)`。`op` は `oadd`、`osub`(0 で止まる)、`omul`、`odiv`、`omod`。0 で割ると商は 0、剰余は被除数。

コンパイラは式を一時レジスタで評価し、文を可変長 RISC ブロックへ展開し、番地表でジャンプ先を解決する。証明(`lang/notary/proof.af`、等式定理 47 本)の地図:

| 定理群 | 何を示すか |
|---|---|
| `exec_op` | `mkop` が五つの二項演算を RISC 一命令として正しく実行する |
| `ecode_run`, `eregs_val`, `eregs_pres` | 式コードの構造実行、結果の値、下位レジスタの不変 |
| `len_ecode`, `lenR_bcode`, `addr_cons`, `loc` | ブロック長と、文 `l` の番地 `addr p l` |
| `lin_ecode`, `linblock` | ブロックが直線的で、`run` を構造的実行として扱えること |
| `step_set` … `step_store` | 各文を `blen` 歩走らせたときの source 1 歩との対応 |
| `stepR`, `runR`, `progress`, `sat_core` | n 歩へ持ち上げ、`Sat` の観測と進行を得る |
| `sim_inc` … `sim_hlt`, `simC`, `runC`, `complete_core` | Minsky の埋め込みと `Complete` |

機械側の汎用補題は `lang/machine_lemmas.lang` にある。`bridge` は、番地 `a` に置かれた直線 RISC 列をその長さだけ `run` した結果が構造的実行 `srun` と一致することを示す。

### Codicil: ブロック構造を Notary 経由で

Codicil の式と I/O は Notary と同じ(`assign`・`store`・`read`・`write`)で、制御は構造化されていて goto がない。`(seq s t)`、`(when e s t)`(`e ≠ 0` なら `s`、そうでなければ `t`)、`(while e s)`、`(skip)`、`(stop)`。意味は大ステップで、fuel は `while` の周回数を数える。

```lisp
; echo: 1 バイト読み、0 でないあいだ、書いて次を読む
(def main Cm (seq (read 0) (while (evar 0) (seq (write (evar 0)) (read 0)))))
```

プログラムファイルにはカーネルの関数を定義してコードを組み立ててよい。文字列の出力は「バイトの列 → `write` の並び」という関数になる(マクロはただの関数)。

コンパイラは入れ子のブロックを番号付きの Notary の文へ平らにし(ジャンプ先を埋める)、`notary.compiler` に渡す。証明(`lang/codicil/proof.af`、等式定理 81 本)の地図:

| 定理群 | 何を示すか |
|---|---|
| `cst`, `tgt`, `Ok`, `at`, `SIM` | Notary の歩数、実行後の対応、配置の定義と、翻訳の正しさの命題 |
| `sim_eval_te`, `sim_fetch_lo/hi`, `sim_at_*`, `cend_len` | 式の翻訳、連結した文の列の取得、配置の分割、置き終わりの番号 |
| `sim_step1`, `sim_jz`, `sim_cont`, `sim_cont1` | Notary の 1 歩、分岐、続行中だけ続きを走らせる合成 |
| `sim` | どの文・fuel・配置・状態でも、翻訳を走らせた Notary と Codicil の意味が対応する(大ステップと小ステップの模倣) |
| `sat_prog`, `sat_obs`, `sat_from_sim` | 進行、観測の一致、`sim` と `notary.satisfaction` から Codicil の `Sat` を組み立てる |
| `cpl_minstr`, `cpl_disp`, `cpl_step`, `cpl_go`, `complete` | Minsky の 1 歩 = `while 1` の 1 周、n 歩へ持ち上げて `Complete` |

## 信頼境界と実機境界

論理的な信頼基盤は次の二つだけである。

1. `src/kernel/`: 帰納型、再帰子、等式除去、β/δ/ι 簡約、型検査を持つ CIC の小断片。
2. `src/reg/`: 14 命令 RISC VM。`lang/machine.lang` の `exec1` / `step1` と命令ごとに対応する。

言語・コンパイラ・証明・課題・解答はすべてユーザー入力で、読み込みのたびに検査する。ローダと契約検査は読み込み順と予約語を強制するだけで、仮定を足さない。

`src/kernel/term.rs` は App ノードの自由変数上界を非公開 `Fv` としてキャッシュし、`shift` / `subst` は上界が cutoff 以下の部分木を共有する。テストは 20,000 個の生成項で素朴な実装と照合する。

カーネルの `Nat` は無制限だが VM の語は非負 `i64` である。`src/reflect.rs` は即値・レジスタ番号・ジャンプ先が収まらなければ実行を拒否し、VM は加算・乗算のあふれで wrap せず `Overflow` で止まる。fuel 切れと Overflow では、それまでの stdout を接頭辞として報告する。

## テストと応募物

```sh
cargo test --release   # = just test
just demo
just task
just verify
just zip
```

release test は unit test 5 本と end-to-end test 17 本。Notary と Codicil の契約、各例の実機出力、課題 echo・sum・FizzBuzz・入力 n までの FizzBuzz・ソートの解答(echo は Notary と Codicil)、テストだけ通すハックの拒否、課題の書き換えの拒否、偽のコンパイラの拒否、公理・再定義・機械を参照する `spec` の拒否、カーネルで評価した `spec` と実機の一致を含む。

`just zip` は応募物全体(`authors.markdown` を除く)に作者を特定する情報がないことを確かめてから `entry.zip` を作る。作者情報は `authors.markdown` だけに置く。

## 構成

```text
lang/std.lang             Bool、Nat 算術、関数メモリ、Obs など機械に依存しない基盤
lang/machine.lang         RISC のカーネル内モデルと Sat
lang/machine_lemmas.lang  RISC 実行の補題
lang/minsky.lang          cout 付き 2 カウンタ Minsky と Complete
lang/task.lang            Solves と machine_solves
lang/notary/              Notary(spec.af・impl.af・proof.af)
lang/codicil/             Codicil(impl.af が Notary を取り込む)
examples/                 *.prog.af(Notary)、*.codicil.af(Codicil)、perjury.impl.af(拒否例)
tasks/                    課題 *.task.af、解答、拒否されるハック echo_hack.notary.af
src/meta/loader.rs        段階読み込みと import
src/contract.rs           予約語の検査と、課題の実機上の定理
src/sexp.rs               S 式ローダ、公理・再定義の拒否、名前の接頭辞付け
src/kernel/               証明カーネル
src/reg/                  RISC VM
src/reflect.rs            カーネルの RProg を VM 命令列へ安全に反映
tests/affidavit.rs        end-to-end 検証
```
