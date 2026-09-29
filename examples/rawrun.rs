//! Notary のサンプルを、契約の検査なしで直接コンパイル・実行する(開発用の計測)。
use affidavit::kernel::nterm::{napp, nconst};
use affidavit::kernel::reduce::normalize;
use affidavit::meta::loader::load_framework;
use affidavit::reflect::reflect_rprog;
use affidavit::reg::Vm;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let t0 = Instant::now();
    let mut env = load_framework().unwrap().env;
    for f in &args {
        affidavit::sexp::load_user_str(&mut env, &std::fs::read_to_string(f).unwrap()).unwrap();
    }
    eprintln!("load {:?}", t0.elapsed());
    let t1 = Instant::now();
    let rp = normalize(&env, &napp(nconst("compiler"), nconst("main")).lower());
    let code = reflect_rprog(&env, &rp).unwrap();
    eprintln!("compile {:?} ({} instrs)", t1.elapsed(), code.len());
    let mut vm = Vm::new(vec![]);
    let h = vm.run(&code, 1_000_000_000);
    let bytes: Vec<u8> = vm.output.iter().map(|&w| w as u8).collect();
    print!("{}", String::from_utf8_lossy(&bytes));
    eprintln!("{:?} after {} steps", h, vm.steps);
}
