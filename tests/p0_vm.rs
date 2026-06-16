//! P0 DoD: Layer0 レジスタマシンが手書き命令列を正しく実行する。

use compiler_proof::reg::{asm, Halt, Vm};

fn run(src: &str, input: Vec<i64>) -> (Halt, Vec<i64>) {
    let prog = asm::assemble(src).expect("assemble");
    let mut vm = Vm::new(input);
    let halt = vm.run(&prog, 1_000_000);
    (halt, vm.output)
}

/// EXAMPLE-adder §2 のスタック表現で `1+2+3` を手書きした完全命令列 → 6。
#[test]
fn handwritten_1_2_3_is_6() {
    let src = r#"
        ; sp = r0, スタック先頭 100
          SET r0, 100
        ; push 1
          SET r1, 1
          ST  r0, r1
          SET r2, 1
          ADD r0, r0, r2
        ; push 2
          SET r1, 2
          ST  r0, r1
          SET r2, 1
          ADD r0, r0, r2
        ; addop (pop b, pop a, push a+b)
          SET r2, 1
          SUB r0, r0, r2
          LD  r3, r0
          SUB r0, r0, r2
          LD  r4, r0
          ADD r4, r4, r3
          ST  r0, r4
          ADD r0, r0, r2
        ; push 3
          SET r1, 3
          ST  r0, r1
          SET r2, 1
          ADD r0, r0, r2
        ; addop
          SET r2, 1
          SUB r0, r0, r2
          LD  r3, r0
          SUB r0, r0, r2
          LD  r4, r0
          ADD r4, r4, r3
          ST  r0, r4
          ADD r0, r0, r2
        ; finish: 結果を出力
          SET r2, 1
          SUB r0, r0, r2
          LD  r5, r0
          OUT r5
          HLT
    "#;
    let (halt, out) = run(src, vec![]);
    assert_eq!(halt, Halt::Hlt);
    assert_eq!(out, vec![6]);
}

/// Jz/Jmp のカウントダウンループが停止し 0 を出力する。
#[test]
fn countdown_loop_halts() {
    let src = r#"
          SET r0, 3
        loop:
          JZ  r0, done
          SET r1, 1
          SUB r0, r0, r1
          JMP loop
        done:
          OUT r0
          HLT
    "#;
    let (halt, out) = run(src, vec![]);
    assert_eq!(halt, Halt::Hlt);
    assert_eq!(out, vec![0]);
}

/// 入力テープを読んで足し算して出す。
#[test]
fn reads_input_and_adds() {
    let src = r#"
          IN  r1
          IN  r2
          ADD r3, r1, r2
          OUT r3
          HLT
    "#;
    let (halt, out) = run(src, vec![20, 22]);
    assert_eq!(halt, Halt::Hlt);
    assert_eq!(out, vec![42]);
}

/// 無限ループは fuel を使い切る。
#[test]
fn infinite_loop_runs_out_of_fuel() {
    let prog = asm::assemble("spin:\n  JMP spin\n").unwrap();
    let mut vm = Vm::new(vec![]);
    assert_eq!(vm.run(&prog, 1000), Halt::OutOfFuel);
    assert_eq!(vm.steps, 1000);
}

/// 範囲外 pc は BadPc(HLT がないプログラム)。
#[test]
fn falling_off_end_is_bad_pc() {
    let prog = asm::assemble("  SET r0, 1\n").unwrap();
    let mut vm = Vm::new(vec![]);
    assert_eq!(vm.run(&prog, 1000), Halt::BadPc);
}
