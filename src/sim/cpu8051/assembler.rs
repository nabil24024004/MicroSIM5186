use crate::sim::{Diagnostic, ListingLine};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub struct Assemble8051Result {
    pub bytes: BTreeMap<u16, u8>,
    pub origin: u16,
    pub entry: u16,
    pub line_to_addr: HashMap<usize, u16>,
    pub addr_to_line: HashMap<u16, usize>,
    pub listings: Vec<ListingLine>,
    pub warnings: Vec<Diagnostic>,
    pub errors: Vec<Diagnostic>,
    pub intel_hex: String,
}

impl Assemble8051Result {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

fn is_mnemonic(s: &str) -> bool {
    matches!(
        s.to_ascii_uppercase().as_str(),
        "NOP" | "RET" | "RETI" | "JMP" | "LJMP" | "AJMP" | "SJMP" | "CALL" | "LCALL" | "ACALL"
            | "JZ" | "JNZ" | "JC" | "JNC" | "JB" | "JNB" | "JBC" | "CJNE" | "DJNZ" | "PUSH"
            | "POP" | "SWAP" | "DA" | "RL" | "RLC" | "RR" | "RRC" | "MUL" | "DIV" | "CLR"
            | "SETB" | "CPL" | "INC" | "DEC" | "MOV" | "MOVC" | "MOVX" | "XCH" | "XCHD"
            | "ADD" | "ADDC" | "SUBB" | "ANL" | "ORL" | "XRL" | "ORG" | "EQU" | "DB" | "DW"
            | "END"
    )
}

fn default_symbols() -> HashMap<String, i64> {
    let mut m = HashMap::new();
    // Standard 8051 SFR direct addresses
    let sfrs = [
        ("P0", 0x80),
        ("SP", 0x81),
        ("DPL", 0x82),
        ("DPH", 0x83),
        ("PCON", 0x87),
        ("TCON", 0x88),
        ("TMOD", 0x89),
        ("TL0", 0x8A),
        ("TL1", 0x8B),
        ("TH0", 0x8C),
        ("TH1", 0x8D),
        ("P1", 0x90),
        ("SCON", 0x98),
        ("SBUF", 0x99),
        ("P2", 0xA0),
        ("IE", 0xA8),
        ("P3", 0xB0),
        ("IP", 0xB8),
        ("PSW", 0xD0),
        ("ACC", 0xE0),
        ("B", 0xF0),
    ];
    for (k, v) in sfrs {
        m.insert(k.to_string(), v);
    }

    // Standard 8051 bit-addressable symbols
    let bits = [
        ("IT0", 0x88),
        ("IE0", 0x89),
        ("IT1", 0x8A),
        ("IE1", 0x8B),
        ("TR0", 0x8C),
        ("TF0", 0x8D),
        ("TR1", 0x8E),
        ("TF1", 0x8F),
        ("RI", 0x98),
        ("TI", 0x99),
        ("RB8", 0x9A),
        ("TB8", 0x9B),
        ("REN", 0x9C),
        ("SM2", 0x9D),
        ("SM1", 0x9E),
        ("SM0", 0x9F),
        ("EX0", 0xA8),
        ("ET0", 0xA9),
        ("EX1", 0xAA),
        ("ET1", 0xAB),
        ("ES", 0xAC),
        ("EA", 0xAF),
        ("RXD", 0xB0),
        ("TXD", 0xB1),
        ("INT0", 0xB2),
        ("INT1", 0xB3),
        ("T0", 0xB4),
        ("T1", 0xB5),
        ("WR", 0xB6),
        ("RD", 0xB7),
        ("PX0", 0xB8),
        ("PT0", 0xB9),
        ("PX1", 0xBA),
        ("PT1", 0xBB),
        ("PS", 0xBC),
        ("P", 0xD0),
        ("OV", 0xD2),
        ("RS0", 0xD3),
        ("RS1", 0xD4),
        ("F0", 0xD5),
        ("AC", 0xD6),
        ("CY", 0xD7),
    ];
    for (k, v) in bits {
        m.insert(k.to_string(), v);
    }
    for (base_name, base_addr) in [
        ("P0", 0x80),
        ("TCON", 0x88),
        ("P1", 0x90),
        ("SCON", 0x98),
        ("P2", 0xA0),
        ("IE", 0xA8),
        ("P3", 0xB0),
        ("IP", 0xB8),
        ("PSW", 0xD0),
        ("ACC", 0xE0),
        ("A", 0xE0),
        ("B", 0xF0),
    ] {
        for bit in 0..8 {
            m.insert(format!("{}.{}", base_name, bit), base_addr + bit);
        }
    }
    m
}

/// Strip comments starting with ';' outside single/double quotes.
fn strip_comment(line: &str) -> &str {
    let mut in_sq = false;
    let mut in_dq = false;
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let ch = bytes[i];
        if ch == b'\'' && !in_dq {
            in_sq = !in_sq;
        } else if ch == b'"' && !in_sq {
            in_dq = !in_dq;
        } else if ch == b';' && !in_sq && !in_dq {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// Split comma-separated operands while respecting quotes and parentheses.
fn split_operands(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_sq = false;
    let mut in_dq = false;
    let mut depth = 0i32;
    for ch in s.chars() {
        if ch == '\'' && !in_dq {
            in_sq = !in_sq;
            cur.push(ch);
        } else if ch == '"' && !in_sq {
            in_dq = !in_dq;
            cur.push(ch);
        } else if !in_sq && !in_dq {
            if ch == '(' {
                depth += 1;
                cur.push(ch);
            } else if ch == ')' {
                depth = (depth - 1).max(0);
                cur.push(ch);
            } else if ch == ',' && depth == 0 {
                out.push(cur.trim().to_string());
                cur.clear();
            } else {
                cur.push(ch);
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

#[derive(Debug, Clone)]
enum ExprTok {
    Num(i64),
    Ident(String),
    CurrentPc,
    Plus,
    Minus,
    Mul,
    Div,
    LParen,
    RParen,
    BitAnd,
    BitOr,
    BitXor,
}

fn tokenize_expr(expr: &str) -> Result<Vec<ExprTok>, String> {
    let mut toks = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                toks.push(ExprTok::Plus);
                i += 1;
            }
            '-' => {
                toks.push(ExprTok::Minus);
                i += 1;
            }
            '*' => {
                toks.push(ExprTok::Mul);
                i += 1;
            }
            '/' => {
                toks.push(ExprTok::Div);
                i += 1;
            }
            '(' => {
                toks.push(ExprTok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(ExprTok::RParen);
                i += 1;
            }
            '&' => {
                toks.push(ExprTok::BitAnd);
                i += 1;
            }
            '|' => {
                toks.push(ExprTok::BitOr);
                i += 1;
            }
            '^' => {
                toks.push(ExprTok::BitXor);
                i += 1;
            }
            '$' => {
                toks.push(ExprTok::CurrentPc);
                i += 1;
            }
            '\'' => {
                if i + 2 < chars.len() && chars[i + 2] == '\'' {
                    toks.push(ExprTok::Num(chars[i + 1] as i64));
                    i += 3;
                } else {
                    return Err("Unterminated character literal".into());
                }
            }
            _ if c.is_ascii_alphanumeric() || c == '_' || c == '.' => {
                let start = i;
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
                {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                if let Some(n) = parse_number_literal(&word) {
                    toks.push(ExprTok::Num(n));
                } else {
                    toks.push(ExprTok::Ident(word.to_ascii_uppercase()));
                }
            }
            _ => return Err(format!("Unexpected character '{}' in expression", c)),
        }
    }
    Ok(toks)
}

fn parse_number_literal(s: &str) -> Option<i64> {
    let up = s.trim().to_ascii_uppercase();
    if up.is_empty() {
        return None;
    }
    if let Some(hex) = up.strip_prefix("0X") {
        return i64::from_str_radix(hex, 16).ok();
    }
    // In ASM51, numbers starting with a digit and ending with H/B/O/Q/D are numeric literals
    let first = up.chars().next()?;
    if first.is_ascii_digit() {
        if let Some(hex) = up.strip_suffix('H') {
            return i64::from_str_radix(hex, 16).ok();
        }
        if let Some(bin) = up.strip_suffix('B') {
            if !bin.is_empty() && bin.chars().all(|c| c == '0' || c == '1') {
                return i64::from_str_radix(bin, 2).ok();
            }
        }
        if let Some(oct) = up.strip_suffix('O').or_else(|| up.strip_suffix('Q')) {
            if !oct.is_empty() && oct.chars().all(|c| ('0'..='7').contains(&c)) {
                return i64::from_str_radix(oct, 8).ok();
            }
        }
        if let Some(dec) = up.strip_suffix('D') {
            if !dec.is_empty() && dec.chars().all(|c| c.is_ascii_digit()) {
                return dec.parse::<i64>().ok();
            }
        }
        if up.chars().all(|c| c.is_ascii_digit()) {
            return up.parse::<i64>().ok();
        }
    }
    None
}

struct ExprParser<'a> {
    toks: &'a [ExprTok],
    pos: usize,
    syms: &'a HashMap<String, i64>,
    pc: u16,
}

impl<'a> ExprParser<'a> {
    fn parse_or(&mut self) -> Result<i64, String> {
        let mut lhs = self.parse_xor()?;
        while matches!(self.toks.get(self.pos), Some(ExprTok::BitOr)) {
            self.pos += 1;
            lhs |= self.parse_xor()?;
        }
        Ok(lhs)
    }

    fn parse_xor(&mut self) -> Result<i64, String> {
        let mut lhs = self.parse_and()?;
        while matches!(self.toks.get(self.pos), Some(ExprTok::BitXor)) {
            self.pos += 1;
            lhs ^= self.parse_and()?;
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<i64, String> {
        let mut lhs = self.parse_add()?;
        while matches!(self.toks.get(self.pos), Some(ExprTok::BitAnd)) {
            self.pos += 1;
            lhs &= self.parse_add()?;
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<i64, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            match self.toks.get(self.pos) {
                Some(ExprTok::Plus) => {
                    self.pos += 1;
                    lhs = lhs.wrapping_add(self.parse_mul()?);
                }
                Some(ExprTok::Minus) => {
                    self.pos += 1;
                    lhs = lhs.wrapping_sub(self.parse_mul()?);
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<i64, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.toks.get(self.pos) {
                Some(ExprTok::Mul) => {
                    self.pos += 1;
                    lhs = lhs.wrapping_mul(self.parse_unary()?);
                }
                Some(ExprTok::Div) => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    if rhs == 0 {
                        return Err("Division by zero in expression".into());
                    }
                    lhs /= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<i64, String> {
        match self.toks.get(self.pos) {
            Some(ExprTok::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(ExprTok::Minus) => {
                self.pos += 1;
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_atom(),
        }
    }

    fn parse_atom(&mut self) -> Result<i64, String> {
        match self.toks.get(self.pos).cloned() {
            Some(ExprTok::Num(n)) => {
                self.pos += 1;
                Ok(n)
            }
            Some(ExprTok::CurrentPc) => {
                self.pos += 1;
                Ok(self.pc as i64)
            }
            Some(ExprTok::Ident(name)) => {
                self.pos += 1;
                self.syms
                    .get(&name)
                    .copied()
                    .ok_or_else(|| format!("Undefined symbol '{}'", name))
            }
            Some(ExprTok::LParen) => {
                self.pos += 1;
                let v = self.parse_or()?;
                if !matches!(self.toks.get(self.pos), Some(ExprTok::RParen)) {
                    return Err("Missing ')' in expression".into());
                }
                self.pos += 1;
                Ok(v)
            }
            _ => Err("Invalid expression syntax".into()),
        }
    }
}

fn eval_expr(expr: &str, syms: &HashMap<String, i64>, pc: u16) -> Result<i64, String> {
    let toks = tokenize_expr(expr)?;
    if toks.is_empty() {
        return Err("Empty expression".into());
    }
    let mut p = ExprParser {
        toks: &toks,
        pos: 0,
        syms,
        pc,
    };
    let val = p.parse_or()?;
    if p.pos != toks.len() {
        return Err(format!("Unexpected trailing tokens in '{}'", expr));
    }
    Ok(val)
}

fn parse_reg(op: &str) -> Option<u8> {
    let u = op.trim().to_ascii_uppercase();
    if u.len() == 2 && u.starts_with('R') {
        let d = u.as_bytes()[1];
        if (b'0'..=b'7').contains(&d) {
            return Some(d - b'0');
        }
    }
    None
}

fn parse_ind_ri(op: &str) -> Option<u8> {
    let u = op.trim().to_ascii_uppercase();
    match u.as_str() {
        "@R0" => Some(0),
        "@R1" => Some(1),
        _ => None,
    }
}

fn is_acc(op: &str) -> bool {
    op.trim().eq_ignore_ascii_case("A")
}

fn is_c(op: &str) -> bool {
    op.trim().eq_ignore_ascii_case("C")
}

fn parse_db_items(rest: &str) -> Result<Vec<DbItem>, String> {
    let raw_items = split_operands(rest);
    let mut items = Vec::new();
    for item in raw_items {
        let t = item.trim();
        if t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2 {
            let inner = &t[1..t.len() - 1];
            let chars: Vec<char> = inner.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                if chars[i] == '\'' && i + 1 < chars.len() && chars[i + 1] == '\'' {
                    items.push(DbItem::Byte(b'\''));
                    i += 2;
                } else {
                    items.push(DbItem::Byte(chars[i] as u8));
                    i += 1;
                }
            }
        } else if t.starts_with('"') && t.ends_with('"') && t.len() >= 2 {
            let inner = &t[1..t.len() - 1];
            for ch in inner.bytes() {
                items.push(DbItem::Byte(ch));
            }
        } else {
            items.push(DbItem::Expr(t.to_string()));
        }
    }
    Ok(items)
}

#[derive(Debug, Clone)]
enum DbItem {
    Byte(u8),
    Expr(String),
}

#[derive(Debug, Clone)]
struct ParsedStmt {
    line: usize,
    raw: String,
    mnemonic: String,
    operands: Vec<String>,
    raw_rest: String,
    addr: u16,
    size: u16,
}

fn instr_size(mnem: &str, ops: &[String], raw_rest: &str) -> Result<u16, String> {
    match mnem {
        "ORG" | "EQU" | "END" => Ok(0),
        "DB" => Ok(parse_db_items(raw_rest)?.len() as u16),
        "DW" => Ok((split_operands(raw_rest).len() * 2) as u16),
        "NOP" | "RET" | "RETI" => Ok(1),
        "SWAP" | "DA" | "RL" | "RLC" | "RR" | "RRC" | "MUL" | "DIV" => Ok(1),
        "JMP" => {
            if ops.len() == 1 && ops[0].eq_ignore_ascii_case("@A+DPTR") {
                Ok(1)
            } else {
                Ok(3) // LJMP
            }
        }
        "LJMP" | "LCALL" | "CALL" => Ok(3),
        "AJMP" | "ACALL" | "SJMP" | "JZ" | "JNZ" | "JC" | "JNC" => Ok(2),
        "JB" | "JNB" | "JBC" | "CJNE" => Ok(3),
        "DJNZ" => {
            if ops.len() == 2 && parse_reg(&ops[0]).is_some() {
                Ok(2)
            } else {
                Ok(3)
            }
        }
        "PUSH" | "POP" => Ok(2),
        "CLR" | "SETB" | "CPL" => {
            if ops.len() == 1 && (is_acc(&ops[0]) || is_c(&ops[0])) {
                Ok(1)
            } else {
                Ok(2)
            }
        }
        "INC" | "DEC" => {
            if ops.len() == 1
                && (is_acc(&ops[0])
                    || parse_reg(&ops[0]).is_some()
                    || parse_ind_ri(&ops[0]).is_some()
                    || ops[0].eq_ignore_ascii_case("DPTR"))
            {
                Ok(1)
            } else {
                Ok(2)
            }
        }
        "MOVC" | "MOVX" => Ok(1),
        "XCH" | "XCHD" => {
            if ops.len() == 2
                && (parse_reg(&ops[1]).is_some() || parse_ind_ri(&ops[1]).is_some())
            {
                Ok(1)
            } else {
                Ok(2)
            }
        }
        "MOV" => {
            if ops.len() != 2 {
                return Err("MOV requires 2 operands".into());
            }
            let d = ops[0].trim();
            let s = ops[1].trim();
            if d.eq_ignore_ascii_case("DPTR") {
                return Ok(3);
            }
            if is_c(d) || is_c(s) {
                return Ok(2);
            }
            if is_acc(d) {
                if parse_reg(s).is_some() || parse_ind_ri(s).is_some() {
                    Ok(1)
                } else {
                    Ok(2) // dir or #imm
                }
            } else if parse_reg(d).is_some() || parse_ind_ri(d).is_some() {
                if is_acc(s) {
                    Ok(1)
                } else {
                    Ok(2) // dir or #imm
                }
            } else {
                // dst is direct
                if is_acc(s) || parse_reg(s).is_some() || parse_ind_ri(s).is_some() {
                    Ok(2)
                } else {
                    Ok(3) // MOV dir, dir OR MOV dir, #imm
                }
            }
        }
        "ADD" | "ADDC" | "SUBB" => {
            if ops.len() != 2 {
                return Err(format!("{} requires 2 operands", mnem));
            }
            let s = ops[1].trim();
            if parse_reg(s).is_some() || parse_ind_ri(s).is_some() {
                Ok(1)
            } else {
                Ok(2)
            }
        }
        "ANL" | "ORL" | "XRL" => {
            if ops.len() != 2 {
                return Err(format!("{} requires 2 operands", mnem));
            }
            let d = ops[0].trim();
            let s = ops[1].trim();
            if is_c(d) {
                Ok(2)
            } else if is_acc(d) {
                if parse_reg(s).is_some() || parse_ind_ri(s).is_some() {
                    Ok(1)
                } else {
                    Ok(2)
                }
            } else {
                // dst is direct
                if is_acc(s) {
                    Ok(2)
                } else {
                    Ok(3) // op dir, #imm
                }
            }
        }
        _ => Err(format!("Unsupported 8051 mnemonic '{}'", mnem)),
    }
}

fn direct_or_sym(op: &str, syms: &HashMap<String, i64>, pc: u16) -> Result<u8, String> {
    let t = op.trim();
    if t.eq_ignore_ascii_case("A") || t.eq_ignore_ascii_case("ACC") {
        return Ok(0xE0);
    }
    let v = eval_expr(t, syms, pc)?;
    if !(0..=255).contains(&v) {
        return Err(format!("Direct address {} out of 8-bit range (0..255)", v));
    }
    Ok(v as u8)
}

fn imm8(op: &str, syms: &HashMap<String, i64>, pc: u16) -> Result<u8, String> {
    let t = op.trim();
    let expr = t
        .strip_prefix('#')
        .ok_or_else(|| format!("Expected immediate '#...' instead of '{}'", t))?;
    let v = eval_expr(expr, syms, pc)?;
    Ok((v & 0xFF) as u8)
}

fn imm16(op: &str, syms: &HashMap<String, i64>, pc: u16) -> Result<u16, String> {
    let t = op.trim();
    let expr = t
        .strip_prefix('#')
        .ok_or_else(|| format!("Expected immediate '#...' instead of '{}'", t))?;
    let v = eval_expr(expr, syms, pc)?;
    Ok((v & 0xFFFF) as u16)
}

fn bit_addr(op: &str, syms: &HashMap<String, i64>, pc: u16) -> Result<u8, String> {
    let t = op.trim();
    let v = eval_expr(t, syms, pc)?;
    if !(0..=255).contains(&v) {
        return Err(format!("Bit address {} out of range", v));
    }
    Ok(v as u8)
}

fn rel_offset(target_expr: &str, syms: &HashMap<String, i64>, next_pc: u16) -> Result<u8, String> {
    let target = eval_expr(target_expr.trim(), syms, next_pc)?;
    let diff = target - (next_pc as i64);
    if !(-128..=127).contains(&diff) {
        return Err(format!(
            "Relative branch target '{}' ({:04X}H) out of range (-128..+127) from {:04X}H",
            target_expr, target, next_pc
        ));
    }
    Ok((diff as i8) as u8)
}

fn encode_stmt(stmt: &ParsedStmt, syms: &HashMap<String, i64>) -> Result<Vec<u8>, String> {
    let pc = stmt.addr;
    let next_pc = pc.wrapping_add(stmt.size);
    let m = stmt.mnemonic.as_str();
    let ops = &stmt.operands;
    let mut out = Vec::with_capacity(stmt.size as usize);

    match m {
        "ORG" | "EQU" | "END" => {}
        "DB" => {
            for item in parse_db_items(&stmt.raw_rest)? {
                match item {
                    DbItem::Byte(b) => out.push(b),
                    DbItem::Expr(e) => {
                        let v = eval_expr(&e, syms, pc)?;
                        out.push((v & 0xFF) as u8);
                    }
                }
            }
        }
        "DW" => {
            for op in split_operands(&stmt.raw_rest) {
                let v = eval_expr(&op, syms, pc)? as u16;
                out.push((v >> 8) as u8);
                out.push((v & 0xFF) as u8);
            }
        }
        "NOP" => out.push(0x00),
        "RET" => out.push(0x22),
        "RETI" => out.push(0x32),
        "RR" => out.push(0x03),
        "RL" => out.push(0x23),
        "RRC" => out.push(0x13),
        "RLC" => out.push(0x33),
        "MUL" => out.push(0xA4),
        "DIV" => out.push(0x84),
        "SWAP" => out.push(0xC4),
        "DA" => out.push(0xD4),
        "JMP" => {
            if ops.len() == 1 && ops[0].eq_ignore_ascii_case("@A+DPTR") {
                out.push(0x73);
            } else if ops.len() == 1 {
                let target = eval_expr(&ops[0], syms, pc)? as u16;
                out.push(0x02);
                out.push((target >> 8) as u8);
                out.push((target & 0xFF) as u8);
            } else {
                return Err("JMP requires 1 operand".into());
            }
        }
        "LJMP" => {
            let target = eval_expr(ops.first().ok_or("Missing target")?, syms, pc)? as u16;
            out.extend_from_slice(&[0x02, (target >> 8) as u8, (target & 0xFF) as u8]);
        }
        "LCALL" | "CALL" => {
            let target = eval_expr(ops.first().ok_or("Missing target")?, syms, pc)? as u16;
            out.extend_from_slice(&[0x12, (target >> 8) as u8, (target & 0xFF) as u8]);
        }
        "AJMP" => {
            let target = eval_expr(ops.first().ok_or("Missing target")?, syms, pc)? as u16;
            let op = ((((target >> 8) & 0x07) as u8) << 5) | 0x01;
            out.extend_from_slice(&[op, (target & 0xFF) as u8]);
        }
        "ACALL" => {
            let target = eval_expr(ops.first().ok_or("Missing target")?, syms, pc)? as u16;
            let op = ((((target >> 8) & 0x07) as u8) << 5) | 0x11;
            out.extend_from_slice(&[op, (target & 0xFF) as u8]);
        }
        "SJMP" => {
            let r = rel_offset(ops.first().ok_or("Missing target")?, syms, next_pc)?;
            out.extend_from_slice(&[0x80, r]);
        }
        "JZ" => out.extend_from_slice(&[0x60, rel_offset(ops.first().ok_or("Missing target")?, syms, next_pc)?]),
        "JNZ" => out.extend_from_slice(&[0x70, rel_offset(ops.first().ok_or("Missing target")?, syms, next_pc)?]),
        "JC" => out.extend_from_slice(&[0x40, rel_offset(ops.first().ok_or("Missing target")?, syms, next_pc)?]),
        "JNC" => out.extend_from_slice(&[0x50, rel_offset(ops.first().ok_or("Missing target")?, syms, next_pc)?]),
        "JB" | "JNB" | "JBC" => {
            if ops.len() != 2 {
                return Err(format!("{} requires bit, rel", m));
            }
            let op = match m {
                "JB" => 0x20,
                "JNB" => 0x30,
                _ => 0x10,
            };
            let b = bit_addr(&ops[0], syms, pc)?;
            let r = rel_offset(&ops[1], syms, next_pc)?;
            out.extend_from_slice(&[op, b, r]);
        }
        "CJNE" => {
            if ops.len() != 3 {
                return Err("CJNE requires 3 operands".into());
            }
            let r = rel_offset(&ops[2], syms, next_pc)?;
            if is_acc(&ops[0]) {
                if ops[1].trim().starts_with('#') {
                    out.extend_from_slice(&[0xB4, imm8(&ops[1], syms, pc)?, r]);
                } else {
                    out.extend_from_slice(&[0xB5, direct_or_sym(&ops[1], syms, pc)?, r]);
                }
            } else if let Some(rn) = parse_reg(&ops[0]) {
                out.extend_from_slice(&[0xB8 + rn, imm8(&ops[1], syms, pc)?, r]);
            } else if let Some(ri) = parse_ind_ri(&ops[0]) {
                out.extend_from_slice(&[0xB6 + ri, imm8(&ops[1], syms, pc)?, r]);
            } else {
                return Err("Invalid CJNE operand".into());
            }
        }
        "DJNZ" => {
            if ops.len() != 2 {
                return Err("DJNZ requires 2 operands".into());
            }
            let r = rel_offset(&ops[1], syms, next_pc)?;
            if let Some(rn) = parse_reg(&ops[0]) {
                out.extend_from_slice(&[0xD8 + rn, r]);
            } else {
                out.extend_from_slice(&[0xD5, direct_or_sym(&ops[0], syms, pc)?, r]);
            }
        }
        "PUSH" => out.extend_from_slice(&[0xC0, direct_or_sym(ops.first().ok_or("Missing operand")?, syms, pc)?]),
        "POP" => out.extend_from_slice(&[0xD0, direct_or_sym(ops.first().ok_or("Missing operand")?, syms, pc)?]),
        "CLR" => {
            let op = ops.first().ok_or("Missing operand")?;
            if is_acc(op) {
                out.push(0xE4);
            } else if is_c(op) {
                out.push(0xC3);
            } else {
                out.extend_from_slice(&[0xC2, bit_addr(op, syms, pc)?]);
            }
        }
        "SETB" => {
            let op = ops.first().ok_or("Missing operand")?;
            if is_c(op) {
                out.push(0xD3);
            } else {
                out.extend_from_slice(&[0xD2, bit_addr(op, syms, pc)?]);
            }
        }
        "CPL" => {
            let op = ops.first().ok_or("Missing operand")?;
            if is_acc(op) {
                out.push(0xF4);
            } else if is_c(op) {
                out.push(0xB3);
            } else {
                out.extend_from_slice(&[0xB2, bit_addr(op, syms, pc)?]);
            }
        }
        "INC" => {
            let op = ops.first().ok_or("Missing operand")?;
            if is_acc(op) {
                out.push(0x04);
            } else if op.eq_ignore_ascii_case("DPTR") {
                out.push(0xA3);
            } else if let Some(rn) = parse_reg(op) {
                out.push(0x08 + rn);
            } else if let Some(ri) = parse_ind_ri(op) {
                out.push(0x06 + ri);
            } else {
                out.extend_from_slice(&[0x05, direct_or_sym(op, syms, pc)?]);
            }
        }
        "DEC" => {
            let op = ops.first().ok_or("Missing operand")?;
            if is_acc(op) {
                out.push(0x14);
            } else if let Some(rn) = parse_reg(op) {
                out.push(0x18 + rn);
            } else if let Some(ri) = parse_ind_ri(op) {
                out.push(0x16 + ri);
            } else {
                out.extend_from_slice(&[0x15, direct_or_sym(op, syms, pc)?]);
            }
        }
        "MOVC" => {
            if ops.len() != 2 || !is_acc(&ops[0]) {
                return Err("MOVC requires A, @A+PC or A, @A+DPTR".into());
            }
            let s = ops[1].replace(' ', "").to_ascii_uppercase();
            if s == "@A+PC" {
                out.push(0x83);
            } else if s == "@A+DPTR" {
                out.push(0x93);
            } else {
                return Err(format!("Unsupported MOVC operand '{}'", ops[1]));
            }
        }
        "MOVX" => {
            if ops.len() != 2 {
                return Err("MOVX requires 2 operands".into());
            }
            if is_acc(&ops[0]) {
                let s = ops[1].trim().to_ascii_uppercase();
                if s == "@DPTR" {
                    out.push(0xE0);
                } else if let Some(ri) = parse_ind_ri(&s) {
                    out.push(0xE2 + ri);
                } else {
                    return Err("Invalid MOVX source".into());
                }
            } else if is_acc(&ops[1]) {
                let d = ops[0].trim().to_ascii_uppercase();
                if d == "@DPTR" {
                    out.push(0xF0);
                } else if let Some(ri) = parse_ind_ri(&d) {
                    out.push(0xF2 + ri);
                } else {
                    return Err("Invalid MOVX destination".into());
                }
            } else {
                return Err("MOVX requires accumulator A".into());
            }
        }
        "XCH" => {
            if ops.len() != 2 || !is_acc(&ops[0]) {
                return Err("XCH requires A as first operand".into());
            }
            if let Some(rn) = parse_reg(&ops[1]) {
                out.push(0xC8 + rn);
            } else if let Some(ri) = parse_ind_ri(&ops[1]) {
                out.push(0xC6 + ri);
            } else {
                out.extend_from_slice(&[0xC5, direct_or_sym(&ops[1], syms, pc)?]);
            }
        }
        "XCHD" => {
            if ops.len() != 2 || !is_acc(&ops[0]) {
                return Err("XCHD requires A, @Ri".into());
            }
            let ri = parse_ind_ri(&ops[1]).ok_or("XCHD requires @R0 or @R1")?;
            out.push(0xD6 + ri);
        }
        "MOV" => {
            let d = ops[0].trim();
            let s = ops[1].trim();
            if d.eq_ignore_ascii_case("DPTR") {
                let v = imm16(s, syms, pc)?;
                out.extend_from_slice(&[0x90, (v >> 8) as u8, (v & 0xFF) as u8]);
            } else if is_c(d) {
                out.extend_from_slice(&[0xA2, bit_addr(s, syms, pc)?]);
            } else if is_c(s) {
                out.extend_from_slice(&[0x92, bit_addr(d, syms, pc)?]);
            } else if is_acc(d) {
                if let Some(rn) = parse_reg(s) {
                    out.push(0xE8 + rn);
                } else if let Some(ri) = parse_ind_ri(s) {
                    out.push(0xE6 + ri);
                } else if s.starts_with('#') {
                    out.extend_from_slice(&[0x74, imm8(s, syms, pc)?]);
                } else {
                    out.extend_from_slice(&[0xE5, direct_or_sym(s, syms, pc)?]);
                }
            } else if let Some(rn) = parse_reg(d) {
                if is_acc(s) {
                    out.push(0xF8 + rn);
                } else if s.starts_with('#') {
                    out.extend_from_slice(&[0x78 + rn, imm8(s, syms, pc)?]);
                } else {
                    out.extend_from_slice(&[0xA8 + rn, direct_or_sym(s, syms, pc)?]);
                }
            } else if let Some(ri) = parse_ind_ri(d) {
                if is_acc(s) {
                    out.push(0xF6 + ri);
                } else if s.starts_with('#') {
                    out.extend_from_slice(&[0x76 + ri, imm8(s, syms, pc)?]);
                } else {
                    out.extend_from_slice(&[0xA6 + ri, direct_or_sym(s, syms, pc)?]);
                }
            } else {
                let dst = direct_or_sym(d, syms, pc)?;
                if is_acc(s) {
                    out.extend_from_slice(&[0xF5, dst]);
                } else if let Some(rn) = parse_reg(s) {
                    out.extend_from_slice(&[0x88 + rn, dst]);
                } else if let Some(ri) = parse_ind_ri(s) {
                    out.extend_from_slice(&[0x86 + ri, dst]);
                } else if s.starts_with('#') {
                    out.extend_from_slice(&[0x75, dst, imm8(s, syms, pc)?]);
                } else {
                    let src = direct_or_sym(s, syms, pc)?;
                    // Note: MOV dst_dir, src_dir encodes src FIRST, dst SECOND!
                    out.extend_from_slice(&[0x85, src, dst]);
                }
            }
        }
        "ADD" | "ADDC" | "SUBB" => {
            if !is_acc(&ops[0]) {
                return Err(format!("{} destination must be A", m));
            }
            let base = match m {
                "ADD" => 0x20,
                "ADDC" => 0x30,
                _ => 0x90,
            };
            let s = ops[1].trim();
            if let Some(rn) = parse_reg(s) {
                out.push(base + 0x08 + rn);
            } else if let Some(ri) = parse_ind_ri(s) {
                out.push(base + 0x06 + ri);
            } else if s.starts_with('#') {
                out.extend_from_slice(&[base + 0x04, imm8(s, syms, pc)?]);
            } else {
                out.extend_from_slice(&[base + 0x05, direct_or_sym(s, syms, pc)?]);
            }
        }
        "ANL" | "ORL" | "XRL" => {
            let d = ops[0].trim();
            let s = ops[1].trim();
            let base = match m {
                "ANL" => 0x50,
                "ORL" => 0x40,
                _ => 0x60,
            };
            if is_c(d) {
                let comp = s.starts_with('/');
                let b_expr = s.strip_prefix('/').unwrap_or(s);
                let b = bit_addr(b_expr, syms, pc)?;
                let op = match (m, comp) {
                    ("ANL", false) => 0x82,
                    ("ANL", true) => 0xB0,
                    ("ORL", false) => 0x72,
                    ("ORL", true) => 0xA0,
                    _ => return Err("XRL C not supported".into()),
                };
                out.extend_from_slice(&[op, b]);
            } else if is_acc(d) {
                if let Some(rn) = parse_reg(s) {
                    out.push(base + 0x08 + rn);
                } else if let Some(ri) = parse_ind_ri(s) {
                    out.push(base + 0x06 + ri);
                } else if s.starts_with('#') {
                    out.extend_from_slice(&[base + 0x04, imm8(s, syms, pc)?]);
                } else {
                    out.extend_from_slice(&[base + 0x05, direct_or_sym(s, syms, pc)?]);
                }
            } else {
                let dst = direct_or_sym(d, syms, pc)?;
                if is_acc(s) {
                    out.extend_from_slice(&[base + 0x02, dst]);
                } else if s.starts_with('#') {
                    out.extend_from_slice(&[base + 0x03, dst, imm8(s, syms, pc)?]);
                } else {
                    return Err(format!("Unsupported {} operand '{}'", m, s));
                }
            }
        }
        _ => return Err(format!("Unknown mnemonic {}", m)),
    }
    Ok(out)
}

pub fn format_intel_hex(bytes: &BTreeMap<u16, u8>) -> String {
    let mut out = String::new();
    let keys: Vec<u16> = bytes.keys().copied().collect();
    let mut i = 0;
    while i < keys.len() {
        let start = keys[i];
        let mut chunk = vec![bytes[&start]];
        i += 1;
        while i < keys.len() && chunk.len() < 16 && keys[i] == start + (chunk.len() as u16) {
            chunk.push(bytes[&keys[i]]);
            i += 1;
        }
        let len = chunk.len() as u8;
        let hi = (start >> 8) as u8;
        let lo = (start & 0xFF) as u8;
        let mut sum: u8 = len.wrapping_add(hi).wrapping_add(lo);
        for &b in &chunk {
            sum = sum.wrapping_add(b);
        }
        let cksum = (!sum).wrapping_add(1);
        out.push_str(&format!(":{:02X}{:04X}00", len, start));
        for &b in &chunk {
            out.push_str(&format!("{:02X}", b));
        }
        out.push_str(&format!("{:02X}\n", cksum));
    }
    out.push_str(":00000001FF\n");
    out
}

pub fn assemble_8051(source: &str) -> Assemble8051Result {
    let mut syms = default_symbols();
    let mut stmts = Vec::new();
    let mut errors = Vec::new();
    let warnings = Vec::new();
    let mut pc: u16 = 0x0000;
    let mut origin_set: Option<u16> = None;

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let clean = strip_comment(raw_line).trim();
        if clean.is_empty() {
            continue;
        }

        // Handle optional "LABEL:" prefix
        let mut rest = clean;
        let mut label: Option<String> = None;
        if let Some(colon_pos) = rest.find(':') {
            // Make sure the colon isn't inside quotes
            let prefix = rest[..colon_pos].trim();
            if !prefix.is_empty()
                && !prefix.contains('\'')
                && !prefix.contains('"')
                && !prefix.contains(char::is_whitespace)
            {
                if is_mnemonic(prefix) {
                    errors.push(Diagnostic {
                        line: line_no,
                        message: format!(
                            "Unexpected ':' after mnemonic '{}' (known PDF typo in Exp 02: use '{} {}' without the colon)",
                            prefix,
                            prefix,
                            rest[colon_pos + 1..].trim()
                        ),
                        is_warning: false,
                    });
                    continue;
                }
                label = Some(prefix.to_ascii_uppercase());
                rest = rest[colon_pos + 1..].trim();
            }
        }

        if rest.is_empty() {
            if let Some(lbl) = label {
                syms.insert(lbl, pc as i64);
            }
            continue;
        }

        // Split first token vs rest
        let mut parts = rest.splitn(2, char::is_whitespace);
        let first_tok = parts.next().unwrap_or("").trim();
        let after_first = parts.next().unwrap_or("").trim();

        // Check "<NAME> EQU <EXPR>"
        if !after_first.is_empty() {
            let mut sub_parts = after_first.splitn(2, char::is_whitespace);
            let second_tok = sub_parts.next().unwrap_or("").trim();
            if second_tok.eq_ignore_ascii_case("EQU") {
                let expr = sub_parts.next().unwrap_or("").trim();
                match eval_expr(expr, &syms, pc) {
                    Ok(v) => {
                        syms.insert(first_tok.to_ascii_uppercase(), v);
                    }
                    Err(e) => errors.push(Diagnostic {
                        line: line_no,
                        message: format!("EQU error: {}", e),
                        is_warning: false,
                    }),
                }
                continue;
            }
        }

        // Handle label without colon before mnemonic if first_tok isn't a mnemonic
        let (mnem, raw_rest) = if !is_mnemonic(first_tok) {
            if label.is_none() && !after_first.is_empty() {
                label = Some(first_tok.to_ascii_uppercase());
                let mut p2 = after_first.splitn(2, char::is_whitespace);
                let m2 = p2.next().unwrap_or("").trim().to_ascii_uppercase();
                let r2 = p2.next().unwrap_or("").trim();
                (m2, r2.to_string())
            } else {
                errors.push(Diagnostic {
                    line: line_no,
                    message: format!("Unknown instruction or directive '{}'", first_tok),
                    is_warning: false,
                });
                continue;
            }
        } else {
            (first_tok.to_ascii_uppercase(), after_first.to_string())
        };

        if let Some(lbl) = &label {
            syms.insert(lbl.clone(), pc as i64);
        }

        if mnem == "END" {
            stmts.push(ParsedStmt {
                line: line_no,
                raw: raw_line.to_string(),
                mnemonic: mnem,
                operands: vec![],
                raw_rest,
                addr: pc,
                size: 0,
            });
            break;
        }

        if mnem == "ORG" {
            match eval_expr(&raw_rest, &syms, pc) {
                Ok(v) => {
                    pc = (v & 0xFFFF) as u16;
                    if origin_set.is_none() {
                        origin_set = Some(pc);
                    }
                }
                Err(e) => errors.push(Diagnostic {
                    line: line_no,
                    message: format!("ORG error: {}", e),
                    is_warning: false,
                }),
            }
            continue;
        }

        let operands = if mnem == "DB" || mnem == "DW" {
            vec![]
        } else {
            split_operands(&raw_rest)
        };

        match instr_size(&mnem, &operands, &raw_rest) {
            Ok(sz) => {
                stmts.push(ParsedStmt {
                    line: line_no,
                    raw: raw_line.to_string(),
                    mnemonic: mnem,
                    operands,
                    raw_rest,
                    addr: pc,
                    size: sz,
                });
                pc = pc.wrapping_add(sz);
            }
            Err(e) => errors.push(Diagnostic {
                line: line_no,
                message: e,
                is_warning: false,
            }),
        }
    }

    let mut bytes = BTreeMap::new();
    let mut line_to_addr = HashMap::new();
    let mut addr_to_line = HashMap::new();
    let mut listings = Vec::new();
    let mut first_code_addr: Option<u16> = None;

    for stmt in &stmts {
        if stmt.size == 0 {
            continue;
        }
        match encode_stmt(stmt, &syms) {
            Ok(code) => {
                if first_code_addr.is_none() {
                    first_code_addr = Some(stmt.addr);
                }
                if stmt.mnemonic != "DB" && stmt.mnemonic != "DW" {
                    line_to_addr.insert(stmt.line, stmt.addr);
                    addr_to_line.entry(stmt.addr).or_insert(stmt.line);
                }
                for (i, &b) in code.iter().enumerate() {
                    bytes.insert(stmt.addr.wrapping_add(i as u16), b);
                }
                listings.push(ListingLine {
                    addr: stmt.addr,
                    bytes: code,
                    line: stmt.line,
                    source: stmt.raw.clone(),
                });
            }
            Err(e) => errors.push(Diagnostic {
                line: stmt.line,
                message: e,
                is_warning: false,
            }),
        }
    }

    let origin = origin_set.or(first_code_addr).unwrap_or(0x0000);
    let entry = origin;
    let intel_hex = format_intel_hex(&bytes);

    Assemble8051Result {
        bytes,
        origin,
        entry,
        line_to_addr,
        addr_to_line,
        listings,
        warnings,
        errors,
        intel_hex,
    }
}
