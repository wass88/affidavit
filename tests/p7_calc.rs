//! P7 (残課題2の達成可能スコープ): パイプラインの汎用化実証。
//!
//! adder を第二の演算子(乗算)まで拡張した calc 言語を、フレームワークを一切
//! 特別扱いせずに全層へ通す:
//!   意味論(eval) → コンパイラ(compile) → 形式的正当性証明(L0/compiler_correct/forward_sim)
//!   → メタコンパイラ(ICode→実機 RISC) → P0 VM 実行 → self-host(Layer0 上のメタコンパイラ)
//! これにより「証明フレームワークが adder 専用でない」ことを検証可能な形で示す。
//!
//! 完全な汎用 CICₛ→Layer0 コンパイラとその形式的メタ正当性証明は研究規模のため将来枠。

use compiler_proof::driver;
use compiler_proof::meta::loader;
use compiler_proof::metacc;
use compiler_proof::reg::{Halt, Vm};

/// calc は固定ゴール(compiler_correct)をその拡張言語で満たした上で CIC 評価実行できる。
#[test]
fn calc_verifies_and_evaluates() {
    let env = loader::load_calc().expect("calc must verify against the fixed goal");
    let cases = [
        ("2*3", 6),
        ("1+2*3", 7),       // * が + より優先
        ("2*3+4*5", 26),    // 6 + 20
        ("2+3*4+5", 19),    // 2 + 12 + 5
        ("7*7", 49),
    ];
    for (p, expect) in cases {
        assert_eq!(driver::run_program(&env, p).unwrap(), expect, "eval `{}`", p);
    }
}

/// calc プログラムがメタコンパイラ経由で実機 Layer0 VM 上で正しく走る。
#[test]
fn calc_runs_on_real_vm() {
    let env = loader::load_calc().unwrap();
    for (p, expect) in [("2*3", 6), ("1+2*3", 7), ("2*3+4*5", 26)] {
        let out = driver::run_program_native(&env, p).unwrap();
        assert_eq!(out, vec![expect], "native `{}`", p);
    }
}

/// self-host: Layer0 上で動くメタコンパイラが calc の機械語を生成し、それが走って正答。
/// かつ Rust 版 codegen と一致(不動点)。mulop が全経路を通ることの実証。
#[test]
fn calc_self_hosts() {
    let env = loader::load_calc().unwrap();
    let meta = metacc::meta_layer0();
    for (p, expect) in [("2*3", 6i64), ("1+2*3", 7), ("2*3+4*5", 26), ("9*9", 81)] {
        let stack = driver::compile_to_stack(&env, p).unwrap();

        // Layer0 上のメタコンパイラで機械語化
        let mut vm = Vm::new(metacc::encode_stack(&stack));
        assert_eq!(vm.run(&meta, 10_000_000), Halt::Hlt, "meta halts on `{}`", p);
        let via_layer0 = metacc::decode_risc(&vm.output).unwrap();

        // Rust 版と一致
        assert_eq!(via_layer0, metacc::codegen(&stack), "codegen disagree on `{}`", p);

        // 生成機械語の実行結果が正答
        let mut vm2 = Vm::new(Vec::new());
        vm2.run(&via_layer0, 10_000_000);
        assert_eq!(vm2.output, vec![expect], "machine result `{}`", p);
    }
}
