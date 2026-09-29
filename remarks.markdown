# Affidavit

**Affidavit** is a language for making a language earn the right to run.

Affidavit has no language to write programs in. You invent one, and before a single program may run you must file its affidavit: the syntax, what it means, a compiler to a fixed RISC machine, a proof that the compiler is faithful to that meaning, and a proof that your language is Turing complete. The runner checks all of it on every invocation. If anything is wrong, `main` never runs.

## Why this is an esoteric language

Most esolangs make programs hard to write. Affidavit makes the *right to write programs* hard to earn.

- **The language you program in does not exist until you prove it.** Every Affidavit run takes three files: the specification of your language, its implementation, and finally the program. The first two are the hard part.
- **The paperwork is the program.** Printing the sum of two digits takes 8 statements of Notary. The right to run those 8 statements takes a 98-line specification and 1,681 lines of implementation and proof, 47 theorems in all. The unreadable part of Affidavit is not your program; it is the affidavit you file before you are allowed to write one.
- **Lying is a compile error, and it is caught every time.** Change one word of Notary's compiler (subtraction becomes addition), keep every proof, and the kernel refuses to run anything. There is no `--force`, no warning, no fallback.
- **You cannot pick your own judge.** The machine, the propositions and the Turing-completeness benchmark are fixed by the framework. You may not declare an axiom, redefine anything, or let your meaning peek at the machine. What you prove is what you get.
- **It is still a real programming language.** With Notary you can write FizzBuzz, a prime sieve, string reversal with arrays, and a Brainfuck interpreter. Brainfuck's Hello World then runs on an interpreter written in a language whose compiler has been proven correct, on a machine the kernel models instruction by instruction.
- **Waiting is part of the experience.** Every run re-checks every proof, so FizzBuzz takes a few seconds. Those seconds are the notary reading your affidavit again.

## Quick start

The supplied Dockerfile builds the reference implementation and installs `affidavit` as its entrypoint.

```sh
docker build -t affidavit .
docker run -i --rm affidavit lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af < /dev/null
printf '27' | docker run -i --rm affidavit lang/notary.spec.af lang/notary.impl.af examples/digitsum.prog.af
docker run -i --rm affidavit verify lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af
```

On Ubuntu 24.04, install a current stable Rust toolchain, then:

```sh
cargo build --release
target/release/affidavit lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af < /dev/null
```

The command form is `affidavit <lang.spec.af> <lang.impl.af> <program.prog.af>`: the specification of your language, its implementation, and a program. The specification is loaded first, before the RISC machine exists; then the machine, the implementation and the program. Standard input bytes become the input tape; every output word is written to standard output as its low eight bits. The bundled language is intentionally proof-heavy: loading and checking it takes seconds on the supplied examples, because the proofs are checked on every run.

## What must be sworn

The runner requires these six reserved words. Their types are checked by definitional equality (`conv`), not by a textual convention.

| word | required type and role |
|---|---|
| `main` | `Src`, where `Src` is the domain of `compiler` and is defined in the specification file |
| `spec` | `Nat → Src → List → Obs`: source fuel, program, input tape → observation; defined in the specification file |
| `compiler` | `Src → RProg`, into the framework's fixed RISC program type |
| `embed` | `CP → Src`, from the framework's fixed Minsky-program type |
| `satisfaction` | a proof of `Sat Src compiler spec steps` |
| `complete` | a proof of `Complete Src embed spec cfuel` |

`Obs` contains an output tape and a halted flag. Output tapes are represented newest-first inside the kernel; the VM writes the corresponding outputs to stdout in execution order.

### Satisfaction is an observation-and-progress theorem

`Sat`, fixed in `lang/machine.lang`, is not a proposition invented by a language author. For every source fuel `n`, source program `p`, and input `inp`, it requires this equality:

```text
cert (robs (run (steps n p inp) (compiler p) (rinit_in inp)))
     (n ≤ steps n p inp)
= cert (spec n p inp) true
```

In other words, after the author-selected number of target steps, the compiled program has exactly the source observation: both its output tape and whether it has halted. The same equality also proves `n ≤ steps n p inp`.

This progress condition connects the theorem to the runner, which may execute longer than a particular source observation. At any finite VM time `T`, choosing source fuel `T` gives a certified observation at a target time at least `T`; because RISC output only grows, the VM's chronological output so far is a prefix of that source observation's chronological output. If the VM halts, the corresponding source observation has the same output and halted flag.

### Completeness is a fixed Minsky trace simulation

`Complete`, fixed in `lang/minsky.lang`, uses a two-counter Minsky machine extended with `cout`, which appends counter A to its output tape. For every Minsky program `p` and every Minsky step count `n`, it requires:

```text
spec (cfuel p n) (embed p) nil = cobs (crun n p cinit)
```

`cinit` has both counters zero, program counter zero, empty output, and is not halted. So your language must reproduce, under its own meaning, what every Minsky program prints and when it halts, after every number of steps. Since a Minsky machine can compute anything and print it through `cout`, a language that passes is Turing complete.

## The rules of the court

- **The specification comes before the machine.** A language is its specification, the syntax and what it means, and its implementation is a different thing. Affidavit keeps them apart by construction: the specification file is loaded into a world where the RISC machine and the compiler do not exist yet. Its meaning cannot mention them, because there is nothing to mention. The syntax (`Src`) and `spec` must come from that file. Only after it come the machine, then your compiler and the proofs that it honours the specification.
- **The specification may not claim the machine's names.** The machine is loaded after your specification with the same no-redefinition rule, so a specification that defines `run` or `RI` itself is rejected.
- **No axioms.** An axiom would let you swear without proof.
- **No redefinitions.** You cannot replace `Sat`, `Complete`, `run` or the instruction set with something easier.

## Bundled language: Notary

Notary is a complete Affidavit language with variables, unbounded array cells, arithmetic, `goto`, and byte I/O. Its specification, `lang/notary.spec.af`, is 98 lines: the syntax and an interpreter. Its implementation, `lang/notary.impl.af`, is 1,681 lines: the compiler, the Minsky translation, and 47 checked equality theorems. Its compiler is not a one-instruction identity mapping: expressions use temporary registers, statements expand to variable-length RISC blocks, and jump targets are resolved through an address table.

Notary statements are numbered from zero; jumps target statement numbers.

| form | meaning |
|---|---|
| `(sset v e)` | set variable `v` to expression `e` |
| `(sstore a e)` | set array cell numbered by `a` to `e` |
| `(sjz e l)` | jump to statement `l` if `e` is zero |
| `(sjmp l)` | jump to statement `l` |
| `(sgetc v)` | read the next input byte into `v`; EOF is zero |
| `(sputc e)` | append `e` to the output tape |
| `(shalt)` | halt; running off the end also halts |

Expressions are `(enum n)`, `(evar v)`, `(eload e)`, and `(ebin op e1 e2)`, where `op` is `oadd`, `osub` (truncated subtraction), `omul`, `odiv`, or `omod`. Division by zero returns zero; modulo by zero returns the dividend.

```lisp
(def main Pg
  (pcons (sgetc 0)
  (pcons (sjz (evar 0) 4)
  (pcons (sputc (evar 0))
  (pcons (sjmp 0)
  (pcons shalt pnil))))))
```

## Demos

| command | result |
|---|---|
| `affidavit lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af` | `Hello, world!` |
| `affidavit lang/notary.spec.af lang/notary.impl.af examples/fizzbuzz.prog.af` | FizzBuzz from 1 to 100 |
| `affidavit lang/notary.spec.af lang/notary.impl.af examples/primes.prog.af` | primes through 100, using a sieve |
| `printf '27' \| affidavit lang/notary.spec.af lang/notary.impl.af examples/digitsum.prog.af` | `9` and newline |
| `printf 'stressed' \| affidavit lang/notary.spec.af lang/notary.impl.af examples/reverse.prog.af` | `desserts` |
| `printf 'notarized\n' \| affidavit lang/notary.spec.af lang/notary.impl.af examples/cat.prog.af` | input copied to output |
| `printf '<program>!<input>' \| affidavit lang/notary.spec.af lang/notary.impl.af examples/bf.prog.af` | Brainfuck interpreter written in Notary |
| `printf '27' \| affidavit lang/notary.spec.af examples/perjury.impl.af examples/digitsum.prog.af` | rejected before `main` runs |

`examples/perjury.impl.af` is Notary's implementation with one word changed: against the same, correct specification, its compiler translates `osub` (subtraction) into addition, while keeping every proof. The kernel catches the false lemma `exec_op` while loading, and nothing runs. Every other demo shows what Affidavit lets you do; this one shows what it will never let you do.

## Trust boundary and execution boundary

Only two things must be taken on trust:

1. `src/kernel/`: a small Calculus of Inductive Constructions fragment with inductive types, recursors, equality elimination, reduction, and type checking.
2. `src/reg/`: a 14-instruction RISC VM, mirrored instruction-for-instruction by `lang/machine.lang`.

Notary, its compiler, and its proof terms are user-level input and are checked on each load. The loader and contract checker enforce the input discipline; they do not add theorem assumptions.

Kernel naturals are unbounded; VM words are non-negative `i64` values. `src/reflect.rs` refuses to execute a reflected RISC program if an immediate, register index, or jump target does not fit the VM representation. During execution, overflowing addition or multiplication stops the VM with `Overflow` rather than wrapping. In either fuel exhaustion or overflow, the runner reports failure and labels already emitted stdout as a prefix, not as a completed result.

## Files

| path | contents |
|---|---|
| `lang/std.lang` | machine-independent data types and arithmetic support, including `Obs` |
| `lang/machine.lang` | RISC model and canonical `Sat` |
| `lang/machine_lemmas.lang` | reusable RISC lemmas |
| `lang/minsky.lang` | fixed Minsky model and canonical `Complete` |
| `lang/notary.spec.af` | Notary's specification: syntax and meaning |
| `lang/notary.impl.af` | Notary's implementation: compiler, embedding, and proofs |
| `examples/*.prog.af` | Notary programs; `perjury.impl.af` is the rejected false implementation |
| `src/meta/loader.rs` | staged loading: specification, then machine, then implementation |
| `src/contract.rs` | the six-word checks |
| `src/kernel/`, `src/reg/`, `src/reflect.rs` | proof kernel, VM, and checked reflection |
| `tests/affidavit.rs` | end-to-end demos and rejection tests |

`affidavit verify lang/notary.spec.af lang/notary.impl.af examples/hello.prog.af` prints the six contract checks and the 47 checked Notary theorems.
