# Affidavit

**Affidavit** is a language for making a language earn the right to run.

An Affidavit submission is not merely a program and a compiler. Before `main` may execute, its author supplies a source-language syntax, an independent meaning, a compiler to a fixed RISC machine, and machine-checked evidence for two fixed obligations. The runner type-checks all of this on every invocation. If any definition, proof, or contract is wrong, it refuses to run `main`.

The point is deliberately narrow: this is not a new proof assistant, and it does not claim that arbitrary real-world compilers have been verified. It is a programming-language design in which verification of the language implementation is compulsory user paperwork rather than an optional achievement.

## Quick start

The supplied Dockerfile builds the reference implementation and installs `affidavit` as its entrypoint.

```sh
docker build -t affidavit .
docker run -i --rm affidavit lang/notary.lang.af examples/hello.prog.af < /dev/null
printf '27' | docker run -i --rm affidavit lang/notary.lang.af examples/digitsum.prog.af
docker run -i --rm affidavit verify lang/notary.lang.af examples/hello.prog.af
```

On Ubuntu 24.04, install a current stable Rust toolchain, then:

```sh
cargo build --release
target/release/affidavit lang/notary.lang.af examples/hello.prog.af < /dev/null
```

The command form is `affidavit <language.lang.af> <program.prog.af>`. Files are loaded in that order. Standard input bytes become the input tape; every output word is written to standard output as its low eight bits. The bundled language is intentionally proof-heavy: loading and checking it takes seconds on the supplied examples, because the proofs are checked on every run.

## What must be sworn

The runner requires these six reserved words. Their types are checked by definitional equality (`conv`), not by a textual convention.

| word | required type and role |
|---|---|
| `main` | `Src`, where `Src` is the domain of `compiler` |
| `spec` | `Nat → Src → List → Obs`: source fuel, program, input tape → observation |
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

This progress condition connects the theorem to the runner, which may execute longer than a particular source observation. At any finite VM time `T`, choosing source fuel `T` gives a certified observation at a target time at least `T`; because RISC output only grows, the VM's chronological output so far is a prefix of that source observation's chronological output. If the VM halts, the corresponding source observation has the same output and halted flag. This is a finite-trace guarantee, not a claim that the runner has proved a wall-clock termination bound.

### Completeness is a fixed Minsky trace simulation

`Complete`, fixed in `lang/minsky.lang`, uses a two-counter Minsky machine extended with `cout`, which appends counter A to its output tape. For every Minsky program `p` and every Minsky step count `n`, it requires:

```text
spec (cfuel p n) (embed p) nil = cobs (crun n p cinit)
```

`cinit` has both counters zero, program counter zero, empty output, and is not halted. Thus the claim is exactly that the embedded program reproduces, in the source semantics, the output trace and halted flag of every fixed-model Minsky program from that initial state after every finite number of steps. It is the basis for the project's Turing-completeness claim: initial data can be encoded into a Minsky program, and the model can emit values through `cout`.

It does **not** assert equality of every hidden target register or memory cell, nor does it make any assertion about a user language's external I/O protocol beyond its `Obs` result.

## Independence, and its limit

The contract checker walks the delta-closure of `spec`: its type, body, reachable definitions, constructors, and recursors. It rejects `spec` if that closure reaches a name from `machine.lang` or `machine_lemmas.lang`, or the reserved `compiler` definition. This prevents the trivial specification “run my compiled RISC code and call that the meaning.”

This is a syntactic dependency rule, not a theorem that two programs have different meanings. An author can still write a new RISC interpreter from `Nat`, `List`, and fresh definitions. That is not a soundness escape: the kernel still checks that the compiler agrees with that independently written meaning. Affidavit prevents direct reuse of the trusted machine semantics in `spec`; it cannot, and does not claim to, decide semantic independence.

User files may not declare `axiom`s and may not redefine any existing framework name. These rules prevent replacing the proposition, the machine, or a missing proof with an assertion.

## Bundled language: Notary

`lang/notary.lang.af` is a complete Affidavit language with variables, unbounded array cells, arithmetic, `goto`, and byte I/O. It contains 1,771 lines of S-expressions and 47 checked equality theorems. Its compiler is not a one-instruction identity mapping: expressions use temporary registers, statements expand to variable-length RISC blocks, and jump targets are resolved through an address table.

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
| `affidavit lang/notary.lang.af examples/hello.prog.af` | `Hello, world!` |
| `affidavit lang/notary.lang.af examples/fizzbuzz.prog.af` | FizzBuzz from 1 to 100 |
| `affidavit lang/notary.lang.af examples/primes.prog.af` | primes through 100, using a sieve |
| `printf '27' \| affidavit lang/notary.lang.af examples/digitsum.prog.af` | `9` and newline |
| `printf 'stressed' \| affidavit lang/notary.lang.af examples/reverse.prog.af` | `desserts` |
| `printf 'notarized\n' \| affidavit lang/notary.lang.af examples/cat.prog.af` | input copied to output |
| `printf '<program>!<input>' \| affidavit lang/notary.lang.af examples/bf.prog.af` | Brainfuck interpreter written in Notary |
| `printf '27' \| affidavit examples/perjury.lang.af examples/digitsum.prog.af` | rejected before `main` runs |

`examples/perjury.lang.af` changes Notary's compilation of `osub` from subtraction to addition, while retaining the purported proofs. The kernel rejects the false `exec_op` equality during loading. This is intentionally included as a negative example: the contract is not merely documentation.

## Trust boundary and execution boundary

The claimed semantics rests on two deliberately small trusted foundations:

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
| `lang/notary.lang.af` | Notary syntax, semantics, compiler, embedding, and proofs |
| `examples/*.prog.af` | Notary programs; `perjury.lang.af` is the rejected false compiler |
| `src/contract.rs` | six-word and `spec`-independence checks |
| `src/kernel/`, `src/reg/`, `src/reflect.rs` | proof kernel, VM, and checked reflection |
| `tests/affidavit.rs` | end-to-end demos and rejection tests |

`affidavit verify lang/notary.lang.af examples/hello.prog.af` prints the six contract checks and the 47 checked Notary theorems.
