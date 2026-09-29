//! テキストアセンブラ: ニーモニック文字列 → `Vec<Instr>`。
//! ラベルは独立行 `name:` で置き、2 パスで解決する。コメントは `;`。

use super::isa::{Instr, Reg, Word};
use std::collections::HashMap;

/// アセンブル。失敗時は人間可読なエラー文字列を返す。
pub fn assemble(src: &str) -> Result<Vec<Instr>, String> {
    // パス1: 命令行を集め、ラベル → 命令インデックスを記録。
    let mut lines: Vec<(usize, String)> = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    for (lineno, raw) in src.lines().enumerate() {
        let line = raw.split(';').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_suffix(':') {
            let name = name.trim().to_string();
            if name.is_empty() {
                return Err(format!("line {}: empty label", lineno + 1));
            }
            labels.insert(name, lines.len());
            continue;
        }
        lines.push((lineno + 1, line.to_string()));
    }

    // パス2: 命令をパースしラベルを解決。
    let mut out = Vec::with_capacity(lines.len());
    for (lineno, line) in &lines {
        out.push(parse_instr(line, &labels).map_err(|e| format!("line {}: {}", lineno, e))?);
    }
    Ok(out)
}

fn tokenize(line: &str) -> Vec<&str> {
    line.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect()
}

fn parse_reg(t: &str) -> Result<Reg, String> {
    let s = t.strip_prefix('r').or_else(|| t.strip_prefix('R'));
    match s {
        Some(num) => num
            .parse::<Reg>()
            .map_err(|_| format!("bad register `{}`", t)),
        None => Err(format!("expected register, got `{}`", t)),
    }
}

fn parse_imm(t: &str) -> Result<Word, String> {
    t.parse::<Word>().map_err(|_| format!("bad immediate `{}`", t))
}

fn resolve(t: &str, labels: &HashMap<String, usize>) -> Result<usize, String> {
    if let Some(&addr) = labels.get(t) {
        Ok(addr)
    } else {
        t.parse::<usize>()
            .map_err(|_| format!("unknown label or address `{}`", t))
    }
}

fn parse_instr(line: &str, labels: &HashMap<String, usize>) -> Result<Instr, String> {
    let toks = tokenize(line);
    if toks.is_empty() {
        return Err("empty instruction".into());
    }
    let op = toks[0].to_uppercase();
    let arg = |i: usize| -> Result<&str, String> {
        toks.get(i)
            .copied()
            .ok_or_else(|| format!("{}: missing operand {}", op, i))
    };
    let instr = match op.as_str() {
        "SET" => Instr::Set(parse_reg(arg(1)?)?, parse_imm(arg(2)?)?),
        "MOV" => Instr::Mov(parse_reg(arg(1)?)?, parse_reg(arg(2)?)?),
        "ADD" => Instr::Add(parse_reg(arg(1)?)?, parse_reg(arg(2)?)?, parse_reg(arg(3)?)?),
        "SUB" => Instr::Sub(parse_reg(arg(1)?)?, parse_reg(arg(2)?)?, parse_reg(arg(3)?)?),
        "MONUS" => Instr::Monus(parse_reg(arg(1)?)?, parse_reg(arg(2)?)?, parse_reg(arg(3)?)?),
        "MUL" => Instr::Mul(parse_reg(arg(1)?)?, parse_reg(arg(2)?)?, parse_reg(arg(3)?)?),
        "LD" => Instr::Ld(parse_reg(arg(1)?)?, parse_reg(arg(2)?)?),
        "ST" => Instr::St(parse_reg(arg(1)?)?, parse_reg(arg(2)?)?),
        "JZ" => Instr::Jz(parse_reg(arg(1)?)?, resolve(arg(2)?, labels)?),
        "JMP" => Instr::Jmp(resolve(arg(1)?, labels)?),
        "IN" => Instr::In(parse_reg(arg(1)?)?),
        "OUT" => Instr::Out(parse_reg(arg(1)?)?),
        "HLT" => Instr::Hlt,
        other => return Err(format!("unknown opcode `{}`", other)),
    };
    Ok(instr)
}
