# Affidavit

**Affidavit** is a language in which nothing runs on trust. A program must prove that it solves its task, for every input. The language it is written in must first prove that its compiler tells the truth.

## 1. A golf judge only sees test cases

At a code golf contest, the judge runs every entry on a few test cases, and the shortest entry that passes wins. So the winning move is to do exactly what the test cases require and nothing more. Hard-code the expected outputs. Handle only the input lengths the judge happens to use. Stop after the last byte the tests look at. None of this is cheating: it is the rules. The judge can only ask one question, *did these cases pass?*, and the shortest answer to that question is rarely the program anyone meant.

## 2. What we mean is a property

The task never really was "these five cases". "Sort the input" means: *for every input*, the output is in ascending order, and it contains the same values as the input, as many times each. Test cases only sample that sentence. If the judge could check the sentence itself, the hacks would disappear: a program that sorts only the first eight bytes cannot prove anything about every input.

So in Affidavit a task is written as that sentence, as a proposition, and a solution is a program together with a proof of it.

```lisp
; tasks/sort.task.af
(def task (-> List (-> Obs Type0))
  (lambda ((inp List) (o Obs))
    (-> (Eq Bool (bytes inp) true)                               ; for every input of bytes 1..255,
      (both (Eq Bool (oHalted o) true)                          ; the program halts,
        (both (Eq Bool (sorted (rev (oOut o))) true)            ; its output is ascending,
              (forall (x Nat) (Eq Nat (count x (rev (oOut o))) (count x inp))))))))  ; each value as often as in the input
```

The task names no answer and no algorithm. Any language, any algorithm may answer it.

## 3. A property of a program is a property of its language

A proof that "this program sorts" is a proof about what the program *means*, and that is decided by its language. Then the program does not run as it is written: a compiler turns it into machine code, and the machine runs that. If the compiler is wrong, the proof is about a program that never runs. Golf languages are usually defined by their implementation, bugs included, so there is nothing to prove anything against.

So the judge must also ask the language to swear. It must state what its programs mean, compile them to a machine the judge fixes, and prove that the compiled code does what the meaning says.

## 4. Two oaths, checked every time

That is Affidavit. Every run takes two sworn statements, and a small proof kernel checks both, every time.

**The language's oath.** There is no fixed language to write programs in; you bring your own. Its specification (syntax and meaning) is loaded before the machine even exists, so the meaning cannot peek at it. Then come a compiler to a fixed 14-instruction RISC machine, a proof that the compiled code has exactly the meaning's output and halting behaviour (`satisfaction`), and a proof that the language can simulate every Minsky machine, so it is Turing complete (`complete`).

**The program's oath.** A task file holds the proposition, and is loaded before any language. A solution holds a program and a proof that the proposition holds for every input. The kernel then combines the two oaths into the statement the golfer was really asked for: the compiled program, running on the machine, satisfies the task.

The judge now rejects both kinds of lie.

```sh
affidavit task tasks/sort.task.af lang/codicil tasks/sort.codicil.af      # SOLVED, for every input
affidavit task tasks/echo.task.af lang/notary  tasks/echo_hack.notary.af  # REJECTED
printf 27 | affidavit lang/notary/spec.af examples/perjury.impl.af lang/notary/proof.af examples/digitsum.prog.af  # REJECTED
```

`echo_hack` is the golfer's program: it copies only the first eight bytes, which passes `hello`, `abc` and the empty input. It carries the honest solution's proof word for word. The kernel finds that the loop invariant is false for this program and refuses it. `perjury` is the lying language: Notary's compiler with one word changed (subtraction compiled to addition), carrying Notary's own proof. The kernel finds the false lemma and runs nothing.

## 5. What this turns into

Take the judge's demands seriously and you get an esoteric language.

- **The language you program in does not exist until you prove it.** The hard part of every run is the language, not the program.
- **The paperwork is the program.** Printing the sum of two digits takes 8 statements of Notary. The right to run them takes a 98-line specification, a 117-line compiler and 1,569 lines of proof. What is unreadable in Affidavit is not your program; it is the affidavit you file before you may write one.
- **Languages swear on each other's oaths.** The second bundled language, Codicil, has blocks, `when` and `while`, but no compiler to the machine. It translates itself into Notary, imports Notary whole, and builds its oath by citing Notary's. (A codicil is an amendment to a will already in force.)
- **Solutions are proofs.** The bundled Codicil counting sort is about 20 lines of program and 1,000 lines of proof that it meets all three clauses for every input. FizzBuzz up to an input `n` is proved for every `n` by induction over its loop.
- **You cannot pick your own judge.** The machine, the propositions, the Turing-completeness benchmark and the task are fixed before your files are read. No axioms, no redefinitions.
- **It is still a real programming language.** FizzBuzz, a prime sieve, string reversal and a Brainfuck interpreter run. Brainfuck's Hello World runs on an interpreter written in a language whose compiler has been proven correct.
- **Waiting is part of the experience.** Every run re-checks every proof. Running Codicil's FizzBuzz takes under a second; reading its affidavit again takes about ten.

The other tasks bundled are echo and sum (in Notary, and echo again in Codicil), FizzBuzz with and without input, and the sort above.

## Quick start

The supplied Dockerfile builds the reference implementation and installs `affidavit` as its entrypoint.

```sh
docker build -t affidavit .
docker run -i --rm affidavit lang/notary examples/hello.prog.af < /dev/null
docker run -i --rm affidavit lang/codicil examples/fizzbuzz.codicil.af < /dev/null
docker run -i --rm affidavit task tasks/echo.task.af lang/notary tasks/echo.notary.af
```

On Ubuntu 24.04, install a current stable Rust toolchain, then:

```sh
cargo build --release
target/release/affidavit lang/notary examples/hello.prog.af < /dev/null
```

| command | what it does |
|---|---|
| `affidavit <language> <program>` | check the language's oath, compile `main`, run it on the RISC VM |
| `affidavit verify <language> [files…]` | check and report each reserved word, without running |
| `affidavit task <task> <language> <solution>` | check both oaths and the derived machine-level theorem |

`<language>` is a directory containing `spec.af`, `impl.af` and `proof.af`, or those three files given in order. Standard input bytes become the input tape; every output word is written to standard output as its low eight bits.

## Loading order is part of the rules

Files are loaded in stages, and a later stage cannot be seen by an earlier one.

1. The standard library (`lang/std.lang`): numbers, lists, the observation type `Obs`.
2. The task file, in task mode: the property. No language and no machine exist yet.
3. The language's `spec.af`: syntax and meaning. The RISC machine and the compiler do not exist yet, so the meaning cannot mention them.
4. The fixed machine, the fixed Minsky machine, and the fixed propositions `Sat`, `Complete` and `Solves`.
5. The language's `impl.af` (the compiler) and `proof.af` (the oath), then the program or solution.

Every stage after the standard library is loaded with the same rules: no axioms, and no redefinition of any existing name. A specification that claims a machine name makes the machine fail to load; a solution that redefines `task` is rejected.

## What must be sworn

### The language: six reserved words

| word | required type and role |
|---|---|
| `main` | `Src`, where `Src` is the domain of `compiler` and is defined in the specification file |
| `spec` | `Nat → Src → List → Obs`: fuel, program, input tape → observation; defined in the specification file |
| `compiler` | `Src → RProg`, into the framework's fixed RISC program type |
| `embed` | `CP → Src`, from the framework's fixed Minsky-program type |
| `satisfaction` | a proof of `Sat Src compiler spec steps` |
| `complete` | a proof of `Complete Src embed spec cfuel` |

Types are compared by definitional equality, not by name. `Obs` is an output tape and a halted flag.

`Sat` (in `lang/machine.lang`) states, for every fuel `n`, program `p` and input `inp`:

```text
cert (robs (run (steps n p inp) (compiler p) (rinit_in inp))) (n ≤ steps n p inp)
= cert (spec n p inp) true
```

After the author-chosen number of machine steps, the compiled program has exactly the source observation, and the machine has taken at least `n` steps. The progress half connects the theorem to a running VM: at any time, the output so far is a prefix of a sworn output, and if the VM halts, it halts with a sworn output.

`Complete` (in `lang/minsky.lang`) uses a two-counter Minsky machine with an extra `cout` instruction that prints counter A:

```text
spec (cfuel p n) (embed p) nil = cobs (crun n p cinit)
```

Your language must reproduce, under its own meaning, what every Minsky program prints and whether it has halted, after every number of steps. A language that passes is Turing complete.

### The program: two reserved words

| word | required type and role |
|---|---|
| `task` | `List → Obs → Type0`: the problem, as a proposition about an input and an observation; defined in the task file |
| `solution` | a proof of `Solves Src spec main task fuel` |

`Solves` (in `lang/task.lang`) is only the frame around the task: `∀ inp. task inp (spec (fuel inp) main inp)`. The fuel is the author's witness that the program gets there. The runner then type-checks `machine_solves` applied to `satisfaction` and `solution`, which yields `∀ inp. task inp (the RISC machine's observation after steps (fuel inp) main inp steps)`. Because `task` speaks about one observation at a time, any proposition carries over by rewriting with the observation equation in `Sat`.

## Bundled languages

### Notary: `goto`, compiled to RISC

Notary has variables, unbounded array cells, arithmetic, numbered statements and `goto`, and byte I/O. Its compiler evaluates expressions in temporary registers, expands each statement into a variable-length RISC block, and resolves jump targets through an address table. `lang/notary/proof.af` proves it against the machine-independent meaning in `spec.af`: 47 equality theorems.

| form | meaning |
|---|---|
| `(sset v e)` | set variable `v` to `e` |
| `(sstore a e)` | set the variable numbered by `a` to `e` (arrays) |
| `(sjz e l)` | jump to statement `l` if `e` is zero |
| `(sjmp l)` | jump to statement `l` |
| `(sgetc v)` | read the next input byte into `v`; end of input reads 0 |
| `(sputc e)` | output `e` |
| `(shalt)` | halt; running off the end also halts |

Expressions are `(enum n)`, `(evar v)`, `(eload e)` and `(ebin op e1 e2)` with `op` one of `oadd`, `osub` (stops at zero), `omul`, `odiv`, `omod`.

### Codicil: blocks, compiled through Notary

Codicil has the same expressions and I/O as Notary, but structured control and no `goto`: `(seq s t)`, `(when e s t)` (`s` if `e ≠ 0`, else `t`), `(while e s)`, `(skip)`, `(stop)`. Its meaning is big-step; fuel counts `while` iterations.

Its compiler flattens nested blocks into numbered Notary statements, filling in jump targets, and hands the result to `notary.compiler`. The oath has three parts:

- `sim`: running the translated statements on Notary's semantics agrees with Codicil's semantics, for every statement, fuel, placement and state (big-step on one side, small-step on the other);
- `sat_from_sim`: `sim` plus Notary's own `satisfaction` gives `Sat` for Codicil on the RISC machine;
- `complete`: a Minsky program becomes `while 1 { dispatch on pc }`, one iteration per Minsky step.

```lisp
; echo: read a byte; while it is not 0, write it and read the next
(def main Cm (seq (read 0) (while (evar 0) (seq (write (evar 0)) (read 0)))))
```

Program files may define ordinary kernel functions to build code, so string output is a function from a list of bytes to a sequence of `write`s: macros are just functions.

## Demos

| command | result |
|---|---|
| `affidavit lang/notary examples/hello.prog.af` | `Hello, world!` |
| `affidavit lang/notary examples/fizzbuzz.prog.af` | FizzBuzz from 1 to 100 |
| `affidavit lang/notary examples/primes.prog.af` | primes through 100 (sieve) |
| `printf 27 \| affidavit lang/notary examples/digitsum.prog.af` | `9` |
| `printf stressed \| affidavit lang/notary examples/reverse.prog.af` | `desserts` |
| `printf '<program>!<input>' \| affidavit lang/notary examples/bf.prog.af` | a Brainfuck interpreter written in Notary |
| `affidavit lang/codicil examples/fizzbuzz.codicil.af` | FizzBuzz, in Codicil |
| `affidavit lang/codicil examples/primes.codicil.af` | the sieve, in Codicil |
| `affidavit task tasks/echo.task.af lang/notary tasks/echo.notary.af` | SOLVED: echo, for every input |
| `affidavit task tasks/sum.task.af lang/notary tasks/sum.notary.af` | SOLVED: the sum of the input bytes |
| `affidavit task tasks/fizzbuzz.task.af lang/notary tasks/fizzbuzz.notary.af` | SOLVED: FizzBuzz, proved by the kernel running it |
| `affidavit task tasks/fizzbuzz_n.task.af lang/codicil tasks/fizzbuzz_n.codicil.af` | SOLVED: FizzBuzz up to an input n, for every n (Codicil, by induction) |
| `printf '\017' \| affidavit lang/codicil examples/fizzbuzz_n.codicil.af` | FizzBuzz up to 15 |
| `affidavit task tasks/sort.task.af lang/codicil tasks/sort.codicil.af` | SOLVED: sorting, stated as a property (see below) |
| `printf sorting \| affidavit lang/codicil examples/sort.codicil.af` | `ginorst` |
| `affidavit task tasks/echo.task.af lang/codicil tasks/echo.codicil.af` | SOLVED: the same task, in Codicil |
| `affidavit task tasks/echo.task.af lang/notary tasks/echo_hack.notary.af` | REJECTED: passes short tests, fails the oath |
| `printf 27 \| affidavit lang/notary/spec.af examples/perjury.impl.af lang/notary/proof.af examples/digitsum.prog.af` | REJECTED before `main` runs |

`examples/perjury.impl.af` is Notary's compiler with one word changed: subtraction is compiled to addition. It is paired with Notary's unchanged specification and unchanged proof. The kernel catches the false lemma `exec_op` while loading, and nothing runs.

## Trust boundary

Only two things must be taken on trust:

1. `src/kernel/`: a small Calculus of Inductive Constructions fragment with inductive types, recursors, equality elimination, reduction and type checking.
2. `src/reg/`: a 14-instruction RISC VM, mirrored instruction for instruction by `lang/machine.lang`.

Languages, compilers, proofs, tasks and solutions are all user input, checked on every load. The loader and the contract checker enforce the loading order and the reserved words; they add no assumptions.

Kernel numbers are unbounded; VM words are non-negative `i64`. `src/reflect.rs` refuses to run a compiled program whose constants do not fit, and the VM stops with `Overflow` rather than wrapping. On fuel exhaustion or overflow the runner reports failure and labels the output so far as a prefix.

## Files

| path | contents |
|---|---|
| `lang/std.lang` | machine-independent data types and lemmas, `Obs` |
| `lang/machine.lang`, `lang/machine_lemmas.lang` | the RISC model, `Sat`, reusable machine lemmas |
| `lang/minsky.lang` | the Minsky model and `Complete` |
| `lang/task.lang` | `Solves` and `machine_solves` |
| `lang/notary/` | Notary: `spec.af`, `impl.af`, `proof.af` |
| `lang/codicil/` | Codicil: `spec.af`, `impl.af` (imports Notary), `proof.af` |
| `examples/` | programs (`*.prog.af` Notary, `*.codicil.af` Codicil) and `perjury.impl.af` |
| `tasks/` | task files (`*.task.af`), solutions, and the rejected `echo_hack.notary.af` |
| `src/meta/loader.rs` | staged loading and `import` |
| `src/contract.rs` | the reserved-word checks and the machine-level task theorem |
| `src/kernel/`, `src/reg/`, `src/reflect.rs` | proof kernel, VM, checked reflection |
| `tests/affidavit.rs` | end-to-end demos and rejection tests |
