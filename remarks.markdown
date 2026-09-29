# Affidavit

> Execution is not a right. It is a sworn statement, notarized by a proof kernel.

In most languages you write a program and the compiler runs it.
In Affidavit you are not allowed to write *the* language. You must first bring your own:

1. its **syntax** (an inductive type),
2. its **meaning** (a structural interpreter — the specification),
3. a **compiler** from it down to a fixed RISC machine,
4. a sworn statement that the compiler is **faithful** to the meaning, for all programs, all inputs and all step counts,
5. a sworn statement that the language is **Turing complete**, by running an arbitrary Minsky machine,
6. and only then, a **program**.

All six are ordinary definitions in one S-expression file. Loading the file type-checks every
definition in a small Calculus of Inductive Constructions kernel, so a statement that fails to
check stops the load and nothing runs. The runner then normalizes `(compiler main)` to RISC code
and executes it on the real register machine.

The bundled language `lang/ram.lang.af` is 850 lines of S-expressions. Its main purpose is to add two digits.

## Quick start

With Docker:

```sh
docker build -t affidavit .
printf 27 | docker run -i --rm affidavit lang/ram.lang.af examples/digitsum.prog.af   # 9
docker run -i --rm affidavit lang/ram.lang.af examples/hello.prog.af < /dev/null     # Hello, world!
printf 27 | docker run -i --rm affidavit examples/perjury.lang.af examples/digitsum.prog.af
# REJECTED: a sworn statement failed the kernel check. main was not run.
```

Without Docker (Ubuntu 24.04): install Rust (`curl https://sh.rustup.rs -sSf | sh`), then

```sh
cargo build --release
printf 27 | target/release/affidavit lang/ram.lang.af examples/digitsum.prog.af
```

The command line is `affidavit <language.lang.af> <program.prog.af>`. The files are loaded in order
into one environment. stdin bytes go to the input tape; each word written to the output tape is
written to stdout as one byte.

## The three demos

| command | what happens |
|---|---|
| `printf 27 \| affidavit lang/ram.lang.af examples/digitsum.prog.af` | prints `9`. The language `ram` (a register machine with I/O, arithmetic and jumps) has sworn and been verified; `digitsum` is 18 instructions of it. |
| `affidavit lang/ram.lang.af examples/hello.prog.af` | prints `Hello, world!`. |
| `printf 27 \| affidavit examples/perjury.lang.af examples/digitsum.prog.af` | refuses to run. `perjury.lang.af` is `lang/ram.lang.af` with **one line** changed: the compiler translates subtraction into addition. The author still attached the same proof. The kernel finds the lie in the lemma `exec_agen1` and `main` never runs. |

`affidavit verify lang/ram.lang.af examples/digitsum.prog.af` lists each reserved word with ✓/✗ and the theorems that were checked.

## The six reserved words

The runner refuses to execute unless the environment defines all of these, with these types:

| word | what it must be |
|---|---|
| `main` | a program of your language (a value of its syntax type) |
| `spec` | the meaning of your language |
| `compiler` | a function from your syntax to `RProg`, the fixed RISC machine. You may not invent your own target. |
| `embed` | a translation from the fixed 2-counter Minsky machine `CP` into your language |
| `satisfaction` | a proof of `Sat Src compiler spec`: for all fuel, programs and states, running the compiled code on RISC equals `spec`. |
| `complete` | a proof of `Complete Prg embed spec cost`: every Minsky step is faithfully reproduced by your language. |

You never write the propositions yourself. `Sat` and `Complete` are fixed by the framework
(`lang/risc.lang`, `lang/risc_bridge.lang`) and the runner compares them to your types by
definitional equality, not by string matching. You supply only proofs, and a proof is a plain
term built from `refl`, equality elimination and the recursors of inductive types. There are no
tactics and no function extensionality. Your files may not declare an `axiom` and may not redefine
anything that already exists, so a perjurer can neither assume the statement nor rewrite `Sat`.

## What is trusted

1. The RISC register machine (`src/reg`, 13 instructions).
2. The proof kernel (`src/kernel`): a fragment of CIC with inductive types, recursors,
   `Eq`/`J`, universe checks and strict positivity.

Everything else (languages, meanings, compilers, proofs) is user-written and machine-checked.

## Honest limitations

- The kernel models registers as unbounded naturals; the VM uses 64-bit words. Programs that
  exceed 2^63 leave the verified model.
- Output bytes are the low 8 bits of each output word.
- Loading `lang/ram.lang.af` takes several seconds, because every proof is re-checked on every run.
  That is how an affidavit works.

## Files

- `lang/ram.lang.af`: the language used by the demos (syntax, meaning, compiler, `satisfaction`, `embed`, `complete`)
- `examples/`: `digitsum.prog.af`, `hello.prog.af`, `perjury.lang.af`
- `lang/risc.lang`, `lang/risc_bridge.lang`: the framework: RISC inside the kernel, `Sat`, `Complete`, Minsky `CP`
- other `lang/*.lang`: earlier languages built on the same kernel (a calculator with a verified compiler,
  an imperative language with `while`, Brainfuck, a counter machine)
- `README.md`, `DESIGN.md`, `PROOF.md`, `BOOTSTRAP.md`, `DECISIONS.md`: design notes (in Japanese)
- `cargo test`: 67 tests, including ones that check that `perjury.lang.af`, an `axiom` and a redefinition of `Sat` are rejected
