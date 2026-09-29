# Affidavit

> Execution is not a right. It is a sworn statement, notarized by a proof kernel.

Every language asks you to trust it. You write a program, a compiler turns it into machine code,
and you hope the two mean the same thing. Affidavit refuses to hope.

In Affidavit there is no language to write programs in. You bring your own, and before a single
program may run you must file an affidavit about it:

1. its **syntax**,
2. its **meaning**, as an interpreter that is not allowed to mention the machine,
3. a **compiler** from it to a fixed RISC machine,
4. a sworn proof that the compiled code **behaves exactly as the meaning says**, for every program, every input and every step count,
5. a **translation** of an arbitrary Minsky machine into your language,
6. a sworn proof that the translation **reproduces every Minsky machine** (so your language is Turing complete).

Only then does it accept a **program**. A small proof kernel checks every statement on every run.
You cannot declare an axiom, you cannot redefine what must be proven, and you cannot choose your
own target machine. If one statement is false, nothing runs. Not a warning, not a fallback:
nothing.

This is not a thought experiment. The bundled language, **Notary**, is a real, if modest,
programming language: variables, arrays, arithmetic, `goto` and byte I/O. Its compiler does real
work. It expands each statement into a variable-length block of machine instructions, evaluates
expressions in temporary registers, and resolves jump targets through an address table in a second
pass. Its affidavit is 1,771 lines of S-expressions and 47 theorems, and the kernel accepts all of
them. With it you can write FizzBuzz, a prime sieve, or a Brainfuck interpreter.

The unreadable part of this language is not its programs. It is the paperwork you must complete
before you are allowed to write one.

## Quick start

With Docker:

```sh
docker build -t affidavit .
docker run -i --rm affidavit lang/notary.lang.af examples/fizzbuzz.prog.af < /dev/null
printf 27 | docker run -i --rm affidavit examples/perjury.lang.af examples/digitsum.prog.af
# REJECTED: a sworn statement failed the kernel check. main was not run.
```

Without Docker (Ubuntu 24.04): install Rust (`curl https://sh.rustup.rs -sSf | sh`), then

```sh
cargo build --release
target/release/affidavit lang/notary.lang.af examples/fizzbuzz.prog.af < /dev/null
```

Usage: `affidavit <language.lang.af> <program.prog.af>`. The files are loaded in order. stdin bytes
go to the input tape. Each word written to the output tape goes to stdout as one byte. A run takes
a few seconds, because every proof is checked again each time. That is how an affidavit works.

## Demos

| command | output |
|---|---|
| `affidavit lang/notary.lang.af examples/hello.prog.af` | `Hello, world!` |
| `affidavit lang/notary.lang.af examples/fizzbuzz.prog.af` | FizzBuzz, 1 to 100 |
| `affidavit lang/notary.lang.af examples/primes.prog.af` | the primes up to 100 (sieve of Eratosthenes) |
| `printf 27 \| affidavit lang/notary.lang.af examples/digitsum.prog.af` | `9` |
| `printf stressed \| affidavit lang/notary.lang.af examples/reverse.prog.af` | `desserts` |
| `printf 'hi\n' \| affidavit lang/notary.lang.af examples/cat.prog.af` | `hi` |
| `printf '<brainfuck>!<input>' \| affidavit lang/notary.lang.af examples/bf.prog.af` | a Brainfuck interpreter written in Notary |
| `printf 27 \| affidavit examples/perjury.lang.af examples/digitsum.prog.af` | **REJECTED** |

`perjury.lang.af` is `notary.lang.af` with **one word** changed: its compiler translates
subtraction into addition. The author still attached the same affidavit, the same 1,771 lines,
the same promises. The kernel finds the lie in the lemma `exec_op`, and `main` never runs. This
refusal is the heart of the language. Every other demo shows what Affidavit lets you do; this one
shows what it will never let you do.

Hello World in Brainfuck, run by a Brainfuck interpreter written in Notary, compiled by a compiler
proven correct, on a machine the kernel models instruction by instruction:

```sh
printf '++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.!' \
  | affidavit lang/notary.lang.af examples/bf.prog.af
```

`affidavit verify lang/notary.lang.af examples/hello.prog.af` lists the six reserved words with
✓/✗ and every theorem that was checked.

## Notary

A program is a list of statements, numbered from 0. Jumps go to statement numbers.

| statement | meaning |
|---|---|
| `(sset v e)` | variable v := e |
| `(sstore a e)` | variable number a := e (arrays) |
| `(sjz e l)` | if e = 0 go to statement l |
| `(sjmp l)` | go to statement l |
| `(sgetc v)` | v := next input byte (0 at the end) |
| `(sputc e)` | output e as a byte |
| `(shalt)` | stop (so does running off the end) |

Expressions: `(enum n)`, `(evar v)`, `(eload e)` (the variable numbered e), and
`(ebin op e1 e2)` with `oadd`, `osub` (stops at 0), `omul`, `odiv`, `omod` (dividing by 0 gives 0,
and the remainder is the dividend).

```lisp
(def main Pg
  (pcons (sgetc 0)                  ; 0: c := next byte
  (pcons (sjz (evar 0) 4)           ; 1: stop at the end
  (pcons (sputc (evar 0))           ; 2: print c
  (pcons (sjmp 0)                   ; 3
  (pcons shalt pnil))))))           ; 4
```

A program file may also contain helper definitions. `bf.prog.af` defines `neq`, `code` and `cell`
and uses them like macros.

The compiler turns each statement into a variable-length block of RISC instructions. Expressions
are evaluated in temporary registers, variables live in memory, and jump targets go through an
address table computed in a second pass.

## The six reserved words

The runner refuses to run unless the loaded files define all six, with exactly these types:

| word | type |
|---|---|
| `main` | `Src` (your syntax: the domain of `compiler`) |
| `spec` | `Nat → Src → List → Obs`: fuel, program, input ↦ output tape and halted flag |
| `compiler` | `Src → RProg` (the fixed RISC machine; you cannot pick your own target) |
| `embed` | `CP → Src` (the fixed Minsky machine) |
| `satisfaction` | `Sat Src compiler spec steps`, for a `steps` of your choice |
| `complete` | `Complete Src embed spec fuel`, for a `fuel` of your choice |

You never write the propositions yourself. They are fixed by the framework and compared with your
types up to definitional equality:

- **`Sat`** (`lang/machine.lang`): for all `n`, programs `p` and inputs, running the compiled code
  for `steps n p input` RISC steps gives the same output tape and halted flag as `spec n p input`,
  and `n ≤ steps n p input`. The progress condition makes this meaningful for what the runner
  actually does. When the machine halts, the source halts with the same output. When it does not
  halt, everything printed so far is a prefix of what the source prints.
- **`Complete`** (`lang/minsky.lang`): for every two-counter Minsky machine program (with an
  instruction that prints counter A) and every `n`, your `embed` of it, run on your `spec`,
  prints the same numbers and halts at the same point as the Minsky machine after `n` steps.

The rules:

- A proof is a plain term (`refl`, equality elimination, the recursors of inductive types). There
  are no tactics, and your files may not declare `axiom`s.
- Nothing may be redefined, so you cannot replace `Sat`, `run` or the machine's instruction set.
- `spec` must not depend on the machine: the runner walks every definition `spec` can reach
  and rejects it if it touches `RI`, `RState`, `run`, `compiler`, …. (You could still write
  a RISC interpreter of your own under another name and call that your meaning. That is allowed.
  The proof then shows the compiled code does what that interpreter says, which remains true.)

## What is trusted

1. The RISC machine (`src/reg`, 14 instructions). It is modelled instruction by instruction in
   `lang/machine.lang`. If a value would exceed 2^63, the VM stops with an error instead of
   leaving the model.
2. The proof kernel (`src/kernel`), a small fragment of the Calculus of Inductive Constructions.

Everything else (Notary, its meaning, its compiler and both proofs) is user code and is checked.

## Files

- `lang/notary.lang.af`: the language (syntax, `spec`, `compiler`, `satisfaction`, `embed`, `complete`)
- `examples/*.prog.af`: programs; `examples/perjury.lang.af`: the lie
- `lang/std.lang`, `lang/machine.lang`, `lang/machine_lemmas.lang`, `lang/minsky.lang`: the framework
- `src/`: kernel, S-expression loader, contract checker, RISC VM, runner
- `tests/affidavit.rs`: every demo, the rejections (perjury, `axiom`, redefinition, a machine-dependent
  `spec`), and a check that the kernel's own evaluation of `spec` agrees with the VM

## Why

Compilers are among the most trusted programs we have, and among the least questioned. Verified
compilers exist, but they are monumental projects, built once, by experts, for one language.
Affidavit turns that relationship upside down. Verification is not an achievement you may add
later. It is the price of admission, charged to every language, every time, before the first
instruction executes.

Writing Notary's affidavit meant proving, by hand and without tactics, that a two-pass compiler
with variable-length code blocks is faithful to a meaning that never mentions the machine. Every
`goto`, every temporary register, and every address in the jump table had to be accounted for.
Everything the kernel accepted, it accepted because it was true.

I hope that when you run FizzBuzz and it takes a few seconds longer than you expect, you remember
what those seconds are: a proof, checked again, on your behalf.
