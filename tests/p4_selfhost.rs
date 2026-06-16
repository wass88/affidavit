//! P4 DoD: メタコンパイラ自体が Layer0 VM 上で動き、ユーザープログラムを機械語化する。
//! その機械語がさらに走って正しい結果を出す = 「コンパイラがレジスタマシン上で動く」実証。

use compiler_proof::kernel::env::Env;
use compiler_proof::meta::{adder, base_env};
use compiler_proof::metacc;
use compiler_proof::reg::{Halt, Vm};
use compiler_proof::driver;

fn proven_env() -> Env {
    let mut env = base_env();
    adder::install(&mut env, true).expect("adder must be provable");
    env
}

/// Layer0 上で動くメタコンパイラがユーザープログラムを機械語化し、その機械語が 6 を出す。
#[test]
fn metacompiler_runs_on_layer0_and_emits_working_code() {
    let env = proven_env();
    let stack = driver::compile_to_stack(&env, "1+2+3").unwrap();

    // 1) メタコンパイラ(Layer0命令列)を Layer0 VM で走らせる。
    let meta = metacc::meta_layer0();
    let input = metacc::encode_stack(&stack);
    let mut vm = Vm::new(input);
    assert_eq!(vm.run(&meta, 10_000_000), Halt::Hlt, "metacompiler must halt");

    // 2) 出力(RISC エンコード列)を復号 = ユーザープログラムの機械語。
    let machine = metacc::decode_risc(&vm.output).unwrap();

    // 3) その機械語を実行 → 6。
    let mut vm2 = Vm::new(Vec::new());
    assert_eq!(vm2.run(&machine, 10_000_000), Halt::Hlt);
    assert_eq!(vm2.output, vec![6]);
}

/// 不動点: Layer0 上のメタコンパイラと Rust 版メタコンパイラが同じ機械語を生む。
#[test]
fn layer0_meta_agrees_with_rust_meta() {
    let env = proven_env();
    let meta = metacc::meta_layer0();
    for p in ["0", "5", "1+2+3", "2+2", "9+9+9+9", "3+4+5+6"] {
        let stack = driver::compile_to_stack(&env, p).unwrap();

        let mut vm = Vm::new(metacc::encode_stack(&stack));
        assert_eq!(vm.run(&meta, 10_000_000), Halt::Hlt);
        let via_layer0 = metacc::decode_risc(&vm.output).unwrap();
        let via_rust = metacc::codegen(&stack);

        assert_eq!(via_layer0, via_rust, "metacompilers disagree on `{}`", p);

        // どちらの機械語も正しい結果を出す。
        let expect = driver::run_program(&env, p).unwrap() as i64;
        let mut vm2 = Vm::new(Vec::new());
        vm2.run(&via_layer0, 10_000_000);
        assert_eq!(vm2.output, vec![expect], "wrong result for `{}`", p);
    }
}
