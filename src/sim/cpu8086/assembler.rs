use crate::sim::{Diagnostic, ListingLine};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone)]
pub struct Assemble8086Result {
    pub bytes: BTreeMap<u16, u8>,
    pub origin: u16,
    pub entry: u16,
    pub data_seg: u16,
    pub line_to_addr: HashMap<usize, u16>,
    pub addr_to_line: HashMap<u16, usize>,
    pub listings: Vec<ListingLine>,
    pub warnings: Vec<Diagnostic>,
    pub errors: Vec<Diagnostic>,
    pub intel_hex: String,
}

impl Assemble8086Result {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reg8 {
    Al = 0,
    Cl = 1,
    Dl = 2,
    Bl = 3,
    Ah = 4,
    Ch = 5,
    Dh = 6,
    Bh = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reg16 {
    Ax = 0,
    Cx = 1,
    Dx = 2,
    Bx = 3,
    Sp = 4,
    Bp = 5,
    Si = 6,
    Di = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SegReg {
    Es = 0,
    Cs = 1,
    Ss = 2,
    Ds = 3,
}

fn parse_reg8(s: &str) -> Option<Reg8> {
    match s.trim().to_ascii_uppercase().as_str() {
        "AL" => Some(Reg8::Al),
        "CL" => Some(Reg8::Cl),
        "DL" => Some(Reg8::Dl),
        "BL" => Some(Reg8::Bl),
        "AH" => Some(Reg8::Ah),
        "CH" => Some(Reg8::Ch),
        "DH" => Some(Reg8::Dh),
        "BH" => Some(Reg8::Bh),
        _ => None,
    }
}

fn parse_reg16(s: &str) -> Option<Reg16> {
    match s.trim().to_ascii_uppercase().as_str() {
        "AX" => Some(Reg16::Ax),
        "CX" => Some(Reg16::Cx),
        "DX" => Some(Reg16::Dx),
        "BX" => Some(Reg16::Bx),
        "SP" => Some(Reg16::Sp),
        "BP" => Some(Reg16::Bp),
        "SI" => Some(Reg16::Si),
        "DI" => Some(Reg16::Di),
        _ => None,
    }
}

fn parse_seg(s: &str) -> Option<SegReg> {
    match s.trim().to_ascii_uppercase().as_str() {
        "ES" => Some(SegReg::Es),
        "CS" => Some(SegReg::Cs),
        "SS" => Some(SegReg::Ss),
        "DS" => Some(SegReg::Ds),
        _ => None,
    }
}

fn strip_comment(line: &str) -> &str {
    let mut in_sq = false;
    let mut in_dq = false;
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'\'' && !in_dq {
            in_sq = !in_sq;
        } else if b == b'"' && !in_sq {
            in_dq = !in_dq;
        } else if b == b';' && !in_sq && !in_dq {
            return &line[..i];
        }
    }
    line
}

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
            if ch == '[' || ch == '(' {
                depth += 1;
                cur.push(ch);
            } else if ch == ']' || ch == ')' {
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

fn is_8086_mnemonic(s: &str) -> bool {
    matches!(
        s.to_ascii_uppercase().as_str(),
        "MOV" | "XCHG" | "IN" | "OUT" | "ADD" | "ADC" | "SUB" | "SBB" | "INC" | "DEC" | "NEG"
            | "CMP" | "MUL" | "IMUL" | "DIV" | "IDIV" | "AND" | "OR" | "XOR" | "NOT" | "TEST"
            | "SHL" | "SAL" | "SHR" | "SAR" | "ROL" | "ROR" | "RCL" | "RCR" | "PUSH" | "POP"
            | "CALL" | "RET" | "RETF" | "JMP" | "JE" | "JZ" | "JNE" | "JNZ" | "JC" | "JB"
            | "JNAE" | "JNC" | "JNB" | "JAE" | "JA" | "JNBE" | "JBE" | "JNA" | "JG" | "JNLE"
            | "JGE" | "JNL" | "JL" | "JNGE" | "JLE" | "JNG" | "JS" | "JNS" | "JO" | "JNO"
            | "JP" | "JPE" | "JNP" | "JPO" | "JCXZ" | "LOOP" | "LOOPE" | "LOOPZ" | "LOOPNE"
            | "LOOPNZ" | "NOP" | "HLT" | "CLC" | "STC" | "CMC" | "CLD" | "STD" | "CLI" | "STI"
            | "LEA" | "INT" | "IRET" | "XLAT" | "XLATB" | "MOVSB" | "MOVSW" | "LODSB" | "LODSW"
            | "STOSB" | "STOSW" | "CBW" | "CWD" | "AAA" | "AAS" | "DAA" | "DAS" | "PUSHF"
            | "POPF" | "ORG" | "EQU" | "DB" | "DW" | "END" | "ASSUME" | "SEGMENT" | "ENDS"
            | "PROC" | "ENDP" | "START"
    )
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
}

fn parse_number_literal(s: &str, binary_note: &mut Option<String>) -> Option<i64> {
    let up = s.trim().to_ascii_uppercase();
    if up.is_empty() {
        return None;
    }
    if let Some(hex) = up.strip_prefix("0X") {
        return i64::from_str_radix(hex, 16).ok();
    }
    let first = up.chars().next()?;
    if first.is_ascii_digit() {
        if let Some(hex) = up.strip_suffix('H') {
            return i64::from_str_radix(hex, 16).ok();
        }
        if let Some(bin) = up.strip_suffix('B') {
            if !bin.is_empty() && bin.chars().all(|c| c == '0' || c == '1') {
                if bin.len() == 9 && bin.starts_with('0') {
                    *binary_note = Some(format!(
                        "9-digit binary '{}' accepted as {} (PDF Exp 03 has a leading-zero typo; common-anode '0' is C0H)",
                        s,
                        i64::from_str_radix(bin, 2).unwrap_or(0)
                    ));
                }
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

fn tokenize_expr(expr: &str, binary_note: &mut Option<String>) -> Result<Vec<ExprTok>, String> {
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
            _ if c.is_ascii_alphanumeric() || c == '_' || c == '@' => {
                let start = i;
                while i < chars.len()
                    && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '@')
                {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                if word.eq_ignore_ascii_case("OFFSET") {
                    continue;
                }
                if let Some(n) = parse_number_literal(&word, binary_note) {
                    toks.push(ExprTok::Num(n));
                } else {
                    toks.push(ExprTok::Ident(word.to_ascii_uppercase()));
                }
            }
            _ => return Err(format!("Unexpected '{}' in expression '{}'", c, expr)),
        }
    }
    Ok(toks)
}

fn eval_expr(
    expr: &str,
    syms: &HashMap<String, i64>,
    pc: u16,
    allow_unresolved: bool,
    binary_note: &mut Option<String>,
) -> Result<i64, String> {
    let toks = tokenize_expr(expr, binary_note)?;
    if toks.is_empty() {
        return Err("Empty expression".into());
    }
    struct P<'a> {
        toks: &'a [ExprTok],
        pos: usize,
        syms: &'a HashMap<String, i64>,
        pc: u16,
        allow_unresolved: bool,
    }
    impl<'a> P<'a> {
        fn add(&mut self) -> Result<i64, String> {
            let mut l = self.mul()?;
            loop {
                match self.toks.get(self.pos) {
                    Some(ExprTok::Plus) => {
                        self.pos += 1;
                        l = l.wrapping_add(self.mul()?);
                    }
                    Some(ExprTok::Minus) => {
                        self.pos += 1;
                        l = l.wrapping_sub(self.mul()?);
                    }
                    _ => break,
                }
            }
            Ok(l)
        }
        fn mul(&mut self) -> Result<i64, String> {
            let mut l = self.unary()?;
            loop {
                match self.toks.get(self.pos) {
                    Some(ExprTok::Mul) => {
                        self.pos += 1;
                        l = l.wrapping_mul(self.unary()?);
                    }
                    Some(ExprTok::Div) => {
                        self.pos += 1;
                        let r = self.unary()?;
                        if r == 0 {
                            return Err("Division by zero".into());
                        }
                        l /= r;
                    }
                    _ => break,
                }
            }
            Ok(l)
        }
        fn unary(&mut self) -> Result<i64, String> {
            match self.toks.get(self.pos) {
                Some(ExprTok::Plus) => {
                    self.pos += 1;
                    self.unary()
                }
                Some(ExprTok::Minus) => {
                    self.pos += 1;
                    Ok(-self.unary()?)
                }
                _ => self.atom(),
            }
        }
        fn atom(&mut self) -> Result<i64, String> {
            match self.toks.get(self.pos).cloned() {
                Some(ExprTok::Num(n)) => {
                    self.pos += 1;
                    Ok(n)
                }
                Some(ExprTok::CurrentPc) => {
                    self.pos += 1;
                    Ok(self.pc as i64)
                }
                Some(ExprTok::Ident(id)) => {
                    self.pos += 1;
                    if let Some(&v) = self.syms.get(&id) {
                        Ok(v)
                    } else if self.allow_unresolved {
                        Ok(0)
                    } else {
                        Err(format!("Undefined symbol '{}'", id))
                    }
                }
                Some(ExprTok::LParen) => {
                    self.pos += 1;
                    let v = self.add()?;
                    if !matches!(self.toks.get(self.pos), Some(ExprTok::RParen)) {
                        return Err("Missing ')'".into());
                    }
                    self.pos += 1;
                    Ok(v)
                }
                _ => Err("Invalid expression".into()),
            }
        }
    }
    let mut p = P {
        toks: &toks,
        pos: 0,
        syms,
        pc,
        allow_unresolved,
    };
    let val = p.add()?;
    if p.pos != toks.len() {
        return Err(format!("Unexpected token in '{}'", expr));
    }
    Ok(val)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SizeHint {
    None,
    Byte,
    Word,
}

#[derive(Debug, Clone)]
struct MemRef {
    size_hint: SizeHint,
    rm: u8,
    mod_bits: u8,
    disp: Option<i16>,
    disp_is_16: bool,
}

fn parse_mem_operand(
    op: &str,
    syms: &HashMap<String, i64>,
    var_syms: &HashMap<String, bool>,
    pc: u16,
    allow_unresolved: bool,
    note: &mut Option<String>,
) -> Result<Option<MemRef>, String> {
    let mut s = op.trim();
    let mut hint = SizeHint::None;
    let upper = s.to_ascii_uppercase();
    if let Some(rest) = upper.strip_prefix("BYTE PTR") {
        hint = SizeHint::Byte;
        s = s[s.len() - rest.len()..].trim();
    } else if let Some(rest) = upper.strip_prefix("WORD PTR") {
        hint = SizeHint::Word;
        s = s[s.len() - rest.len()..].trim();
    }

    // Handle LABEL[SI] / [BX+SI+disp] / [disp] / direct variable name
    let has_brackets = s.contains('[');
    if !has_brackets {
        let up = s.to_ascii_uppercase();
        if var_syms.contains_key(&up) && !up.starts_with("OFFSET ") {
            let addr = eval_expr(s, syms, pc, allow_unresolved, note)? as i16;
            return Ok(Some(MemRef {
                size_hint: hint,
                rm: 0b110,
                mod_bits: 0b00,
                disp: Some(addr),
                disp_is_16: true,
            }));
        }
        return Ok(None);
    }

    // Convert SYM[BX] into inner "SYM+BX"
    let expanded = if let Some(b_idx) = s.find('[') {
        let prefix = s[..b_idx].trim();
        let inner = s[b_idx + 1..].trim().trim_end_matches(']').trim();
        if prefix.is_empty() {
            inner.to_string()
        } else {
            format!("{}+{}", prefix, inner)
        }
    } else {
        s.to_string()
    };

    // Split by + and - keeping sign
    let mut has_bx = false;
    let mut has_bp = false;
    let mut has_si = false;
    let mut has_di = false;
    let mut disp_expr = String::new();

    let mut term = String::new();
    let mut sign = '+';
    for ch in expanded.chars().chain(std::iter::once('+')) {
        if (ch == '+' || ch == '-') && !term.trim().is_empty() {
            let t = term.trim().to_ascii_uppercase();
            if sign == '+' && t == "BX" {
                has_bx = true;
            } else if sign == '+' && t == "BP" {
                has_bp = true;
            } else if sign == '+' && t == "SI" {
                has_si = true;
            } else if sign == '+' && t == "DI" {
                has_di = true;
            } else {
                if !disp_expr.is_empty() || sign == '-' {
                    disp_expr.push(sign);
                }
                disp_expr.push_str(term.trim());
            }
            term.clear();
            sign = ch;
        } else if ch == '-' && term.trim().is_empty() {
            sign = '-';
        } else if ch != '+' {
            term.push(ch);
        }
    }

    let rm = match (has_bx, has_bp, has_si, has_di) {
        (true, false, true, false) => 0b000,
        (true, false, false, true) => 0b001,
        (false, true, true, false) => 0b010,
        (false, true, false, true) => 0b011,
        (false, false, true, false) => 0b100,
        (false, false, false, true) => 0b101,
        (false, true, false, false) => 0b110,
        (true, false, false, false) => 0b111,
        (false, false, false, false) => {
            let addr = eval_expr(&disp_expr, syms, pc, allow_unresolved, note)? as i16;
            return Ok(Some(MemRef {
                size_hint: hint,
                rm: 0b110,
                mod_bits: 0b00,
                disp: Some(addr),
                disp_is_16: true,
            }));
        }
        _ => return Err(format!("Invalid 8086 memory addressing '{}'", op)),
    };

    if disp_expr.is_empty() {
        if rm == 0b110 {
            // [BP] requires disp8=0
            Ok(Some(MemRef {
                size_hint: hint,
                rm,
                mod_bits: 0b01,
                disp: Some(0),
                disp_is_16: false,
            }))
        } else {
            Ok(Some(MemRef {
                size_hint: hint,
                rm,
                mod_bits: 0b00,
                disp: None,
                disp_is_16: false,
            }))
        }
    } else {
        let d = eval_expr(&disp_expr, syms, pc, allow_unresolved, note)? as i16;
        Ok(Some(MemRef {
            size_hint: hint,
            rm,
            mod_bits: 0b10,
            disp: Some(d),
            disp_is_16: true,
        }))
    }
}

fn push_modrm(out: &mut Vec<u8>, reg_field: u8, mem: &MemRef) {
    out.push((mem.mod_bits << 6) | ((reg_field & 7) << 3) | (mem.rm & 7));
    if let Some(d) = mem.disp {
        if mem.disp_is_16 {
            out.extend_from_slice(&(d as u16).to_le_bytes());
        } else {
            out.push(d as i8 as u8);
        }
    }
}

#[derive(Debug, Clone)]
struct ParsedLine8086 {
    line: usize,
    raw: String,
    mnemonic: String,
    operands: Vec<String>,
    raw_rest: String,
    addr: u16,
    is_data_only: bool,
}

fn parse_db_dw(rest: &str, is_dw: bool, syms: &HashMap<String, i64>, pc: u16, allow_unresolved: bool, note: &mut Option<String>) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for item in split_operands(rest) {
        let t = item.trim();
        if !is_dw && ((t.starts_with('\'') && t.ends_with('\'')) || (t.starts_with('"') && t.ends_with('"'))) && t.len() >= 2 {
            for b in t[1..t.len() - 1].bytes() {
                out.push(b);
            }
        } else {
            let v = eval_expr(t, syms, pc, allow_unresolved, note)?;
            if is_dw {
                out.extend_from_slice(&((v as u16).to_le_bytes()));
            } else {
                out.push((v & 0xFF) as u8);
            }
        }
    }
    Ok(out)
}

fn encode_8086_stmt(
    stmt: &ParsedLine8086,
    syms: &HashMap<String, i64>,
    var_syms: &HashMap<String, bool>,
    allow_unresolved: bool,
    warnings: &mut Vec<Diagnostic>,
) -> Result<Vec<u8>, String> {
    let pc = stmt.addr;
    let m = stmt.mnemonic.as_str();
    let ops = &stmt.operands;
    let mut note: Option<String> = None;
    let mut out = Vec::new();

    let eval = |expr: &str, n: &mut Option<String>| eval_expr(expr, syms, pc, allow_unresolved, n);

    match m {
        "ORG" | "EQU" | "ASSUME" | "SEGMENT" | "ENDS" | "END" | "PROC" | "ENDP" => {}
        "DB" => {
            out = parse_db_dw(&stmt.raw_rest, false, syms, pc, allow_unresolved, &mut note)?;
        }
        "DW" => {
            out = parse_db_dw(&stmt.raw_rest, true, syms, pc, allow_unresolved, &mut note)?;
        }
        "NOP" => out.push(0x90),
        "HLT" => out.push(0xF4),
        "CLC" => out.push(0xF8),
        "STC" => out.push(0xF9),
        "CLI" => out.push(0xFA),
        "STI" => out.push(0xFB),
        "CLD" => out.push(0xFC),
        "STD" => out.push(0xFD),
        "CMC" => out.push(0xF5),
        "CBW" => out.push(0x98),
        "CWD" => out.push(0x99),
        "AAA" => out.push(0x37),
        "AAS" => out.push(0x3F),
        "DAA" => out.push(0x27),
        "DAS" => out.push(0x2F),
        "PUSHF" => out.push(0x9C),
        "POPF" => out.push(0x9D),
        "XLAT" | "XLATB" => out.push(0xD7),
        "MOVSB" => out.push(0xA4),
        "MOVSW" => out.push(0xA5),
        "LODSB" => out.push(0xAC),
        "LODSW" => out.push(0xAD),
        "STOSB" => out.push(0xAA),
        "STOSW" => out.push(0xAB),
        "IRET" => out.push(0xCF),
        "RET" => {
            if ops.is_empty() {
                out.push(0xC3);
            } else {
                let imm = eval(&ops[0], &mut note)? as u16;
                out.push(0xC2);
                out.extend_from_slice(&imm.to_le_bytes());
            }
        }
        "RETF" => out.push(0xCB),
        "INT" => {
            let v = eval(ops.first().ok_or("INT requires interrupt number")?, &mut note)? as u8;
            if v == 3 {
                out.push(0xCC);
            } else {
                out.extend_from_slice(&[0xCD, v]);
            }
        }
        "PUSH" | "POP" => {
            let op = ops.first().ok_or("Missing operand")?;
            let is_push = m == "PUSH";
            if let Some(r16) = parse_reg16(op) {
                out.push(if is_push { 0x50 } else { 0x58 } + r16 as u8);
            } else if let Some(sr) = parse_seg(op) {
                out.push(((sr as u8) << 3) | if is_push { 0x06 } else { 0x07 });
            } else if let Some(mem) = parse_mem_operand(op, syms, var_syms, pc, allow_unresolved, &mut note)? {
                out.push(if is_push { 0xFF } else { 0x8F });
                push_modrm(&mut out, if is_push { 6 } else { 0 }, &mem);
            } else {
                return Err(format!("Invalid {} operand '{}'", m, op));
            }
        }
        "INC" | "DEC" => {
            let op = ops.first().ok_or("Missing operand")?;
            let is_inc = m == "INC";
            if let Some(r16) = parse_reg16(op) {
                out.push(if is_inc { 0x40 } else { 0x48 } + r16 as u8);
            } else if let Some(r8) = parse_reg8(op) {
                out.push(0xFE);
                out.push(0xC0 | if is_inc { 0 } else { 8 } | (r8 as u8));
            } else if let Some(mem) = parse_mem_operand(op, syms, var_syms, pc, allow_unresolved, &mut note)? {
                let w = if mem.size_hint == SizeHint::Word { 1 } else { 0 };
                out.push(0xFE | w);
                push_modrm(&mut out, if is_inc { 0 } else { 1 }, &mem);
            } else {
                return Err(format!("Invalid {} operand '{}'", m, op));
            }
        }
        "NOT" | "NEG" | "MUL" | "IMUL" | "DIV" | "IDIV" => {
            let op = ops.first().ok_or("Missing operand")?;
            let subop = match m {
                "NOT" => 2,
                "NEG" => 3,
                "MUL" => 4,
                "IMUL" => 5,
                "DIV" => 6,
                _ => 7,
            };
            if let Some(r8) = parse_reg8(op) {
                out.extend_from_slice(&[0xF6, 0xC0 | (subop << 3) | (r8 as u8)]);
            } else if let Some(r16) = parse_reg16(op) {
                out.extend_from_slice(&[0xF7, 0xC0 | (subop << 3) | (r16 as u8)]);
            } else if let Some(mem) = parse_mem_operand(op, syms, var_syms, pc, allow_unresolved, &mut note)? {
                let w = if mem.size_hint == SizeHint::Word { 1 } else { 0 };
                out.push(0xF6 | w);
                push_modrm(&mut out, subop, &mem);
            } else {
                return Err(format!("Invalid {} operand '{}'", m, op));
            }
        }
        "SHL" | "SAL" | "SHR" | "SAR" | "ROL" | "ROR" | "RCL" | "RCR" => {
            if ops.len() != 2 {
                return Err(format!("{} requires dst, count", m));
            }
            let subop = match m {
                "ROL" => 0,
                "ROR" => 1,
                "RCL" => 2,
                "RCR" => 3,
                "SHL" | "SAL" => 4,
                "SHR" => 5,
                _ => 7, // SAR
            };
            let by_cl = ops[1].trim().eq_ignore_ascii_case("CL");
            let count = if by_cl { 1 } else { eval(&ops[1], &mut note)? };
            let v_bit = if by_cl { 0x02 } else { 0x00 };
            if !by_cl && count != 1 {
                return Err("8086 shifts only accept count 1 or CL".into());
            }
            if let Some(r8) = parse_reg8(&ops[0]) {
                out.extend_from_slice(&[0xD0 | v_bit, 0xC0 | (subop << 3) | (r8 as u8)]);
            } else if let Some(r16) = parse_reg16(&ops[0]) {
                out.extend_from_slice(&[0xD1 | v_bit, 0xC0 | (subop << 3) | (r16 as u8)]);
            } else {
                return Err(format!("Unsupported shift target '{}'", ops[0]));
            }
        }
        "IN" => {
            if ops.len() != 2 {
                return Err("IN requires AL/AX, port".into());
            }
            let w = if parse_reg16(&ops[0]).is_some() { 1 } else { 0 };
            if ops[1].trim().eq_ignore_ascii_case("DX") {
                out.push(0xEC | w);
            } else {
                let port = eval(&ops[1], &mut note)? as u8;
                out.extend_from_slice(&[0xE4 | w, port]);
            }
        }
        "OUT" => {
            if ops.len() != 2 {
                return Err("OUT requires port, AL/AX".into());
            }
            let w = if parse_reg16(&ops[1]).is_some() { 1 } else { 0 };
            if ops[0].trim().eq_ignore_ascii_case("DX") {
                out.push(0xEE | w);
            } else {
                let port = eval(&ops[0], &mut note)? as u8;
                out.extend_from_slice(&[0xE6 | w, port]);
            }
        }
        "JMP" | "CALL" => {
            let op = ops.first().ok_or("Missing jump/call target")?;
            if let Some(r16) = parse_reg16(op) {
                out.extend_from_slice(&[0xFF, 0xC0 | (if m == "CALL" { 2 } else { 4 } << 3) | (r16 as u8)]);
            } else {
                let target_str = op
                    .trim()
                    .strip_prefix("SHORT ")
                    .or_else(|| op.trim().strip_prefix("short "))
                    .or_else(|| op.trim().strip_prefix("NEAR PTR "))
                    .unwrap_or(op.trim());
                let target = eval(target_str, &mut note)?;
                let next_pc = pc.wrapping_add(3) as i64;
                let rel = (target - next_pc) as i16;
                out.push(if m == "CALL" { 0xE8 } else { 0xE9 });
                out.extend_from_slice(&rel.to_le_bytes());
            }
        }
        "JE" | "JZ" | "JNE" | "JNZ" | "JC" | "JB" | "JNAE" | "JNC" | "JNB" | "JAE"
        | "JA" | "JNBE" | "JBE" | "JNA" | "JG" | "JNLE" | "JGE" | "JNL" | "JL" | "JNGE"
        | "JLE" | "JNG" | "JS" | "JNS" | "JO" | "JNO" | "JP" | "JPE" | "JNP" | "JPO"
        | "JCXZ" | "LOOP" | "LOOPE" | "LOOPZ" | "LOOPNE" | "LOOPNZ" => {
            let op = ops.first().ok_or("Missing branch target")?;
            let opcode = match m {
                "JO" => 0x70,
                "JNO" => 0x71,
                "JC" | "JB" | "JNAE" => 0x72,
                "JNC" | "JNB" | "JAE" => 0x73,
                "JE" | "JZ" => 0x74,
                "JNE" | "JNZ" => 0x75,
                "JBE" | "JNA" => 0x76,
                "JA" | "JNBE" => 0x77,
                "JS" => 0x78,
                "JNS" => 0x79,
                "JP" | "JPE" => 0x7A,
                "JNP" | "JPO" => 0x7B,
                "JL" | "JNGE" => 0x7C,
                "JGE" | "JNL" => 0x7D,
                "JLE" | "JNG" => 0x7E,
                "JG" | "JNLE" => 0x7F,
                "LOOPNE" | "LOOPNZ" => 0xE0,
                "LOOPE" | "LOOPZ" => 0xE1,
                "LOOP" => 0xE2,
                _ => 0xE3, // JCXZ
            };
            let target = eval(op, &mut note)?;
            let next_pc = pc.wrapping_add(2) as i64;
            let diff = target - next_pc;
            if !allow_unresolved && !(-128..=127).contains(&diff) {
                return Err(format!("Short jump target '{}' out of range (-128..+127)", op));
            }
            out.extend_from_slice(&[opcode, (diff as i8) as u8]);
        }
        "LEA" => {
            if ops.len() != 2 {
                return Err("LEA requires r16, mem".into());
            }
            let r = parse_reg16(&ops[0]).ok_or("LEA destination must be 16-bit register")?;
            let mem = parse_mem_operand(&ops[1], syms, var_syms, pc, allow_unresolved, &mut note)?
                .ok_or("LEA source must be memory operand")?;
            out.push(0x8D);
            push_modrm(&mut out, r as u8, &mem);
        }
        "XCHG" => {
            if ops.len() != 2 {
                return Err("XCHG requires 2 operands".into());
            }
            if let (Some(r1), Some(r2)) = (parse_reg16(&ops[0]), parse_reg16(&ops[1])) {
                if r1 == Reg16::Ax {
                    out.push(0x90 + r2 as u8);
                } else if r2 == Reg16::Ax {
                    out.push(0x90 + r1 as u8);
                } else {
                    out.extend_from_slice(&[0x87, 0xC0 | ((r1 as u8) << 3) | (r2 as u8)]);
                }
            } else if let (Some(r1), Some(r2)) = (parse_reg8(&ops[0]), parse_reg8(&ops[1])) {
                out.extend_from_slice(&[0x86, 0xC0 | ((r1 as u8) << 3) | (r2 as u8)]);
            } else {
                return Err("Unsupported XCHG operands".into());
            }
        }
        "MOV" => {
            if ops.len() != 2 {
                return Err("MOV requires 2 operands".into());
            }
            let d = ops[0].trim();
            let s = ops[1].trim();
            if let (Some(dr), Some(sr)) = (parse_reg8(d), parse_reg8(s)) {
                out.extend_from_slice(&[0x88, 0xC0 | ((sr as u8) << 3) | (dr as u8)]);
            } else if let (Some(dr), Some(sr)) = (parse_reg16(d), parse_reg16(s)) {
                out.extend_from_slice(&[0x89, 0xC0 | ((sr as u8) << 3) | (dr as u8)]);
            } else if let (Some(dr), Some(sr)) = (parse_reg16(d), parse_seg(s)) {
                out.extend_from_slice(&[0x8C, 0xC0 | ((sr as u8) << 3) | (dr as u8)]);
            } else if let (Some(sr), Some(dr)) = (parse_seg(d), parse_reg16(s)) {
                out.extend_from_slice(&[0x8E, 0xC0 | ((sr as u8) << 3) | (dr as u8)]);
            } else if let Some(dr) = parse_reg8(d) {
                if let Some(mem) = parse_mem_operand(s, syms, var_syms, pc, allow_unresolved, &mut note)? {
                    out.push(0x8A);
                    push_modrm(&mut out, dr as u8, &mem);
                } else {
                    let imm = eval(s, &mut note)? as u8;
                    out.extend_from_slice(&[0xB0 + dr as u8, imm]);
                }
            } else if let Some(dr) = parse_reg16(d) {
                if let Some(mem) = parse_mem_operand(s, syms, var_syms, pc, allow_unresolved, &mut note)? {
                    out.push(0x8B);
                    push_modrm(&mut out, dr as u8, &mem);
                } else {
                    let imm = eval(s, &mut note)? as u16;
                    out.push(0xB8 + dr as u8);
                    out.extend_from_slice(&imm.to_le_bytes());
                }
            } else if let Some(mem) = parse_mem_operand(d, syms, var_syms, pc, allow_unresolved, &mut note)? {
                if let Some(sr) = parse_reg8(s) {
                    out.push(0x88);
                    push_modrm(&mut out, sr as u8, &mem);
                } else if let Some(sr) = parse_reg16(s) {
                    out.push(0x89);
                    push_modrm(&mut out, sr as u8, &mem);
                } else {
                    let imm = eval(s, &mut note)?;
                    if mem.size_hint == SizeHint::Word {
                        out.push(0xC7);
                        push_modrm(&mut out, 0, &mem);
                        out.extend_from_slice(&(imm as u16).to_le_bytes());
                    } else {
                        out.push(0xC6);
                        push_modrm(&mut out, 0, &mem);
                        out.push((imm & 0xFF) as u8);
                    }
                }
            } else {
                return Err(format!("Unsupported MOV operands '{}, {}'", d, s));
            }
        }
        "ADD" | "OR" | "ADC" | "SBB" | "AND" | "SUB" | "XOR" | "CMP" => {
            if ops.len() != 2 {
                return Err(format!("{} requires 2 operands", m));
            }
            let alu_idx: u8 = match m {
                "ADD" => 0,
                "OR" => 1,
                "ADC" => 2,
                "SBB" => 3,
                "AND" => 4,
                "SUB" => 5,
                "XOR" => 6,
                _ => 7, // CMP
            };
            let base = alu_idx << 3;
            let d = ops[0].trim();
            let s = ops[1].trim();
            if let (Some(dr), Some(sr)) = (parse_reg8(d), parse_reg8(s)) {
                out.extend_from_slice(&[base, 0xC0 | ((sr as u8) << 3) | (dr as u8)]);
            } else if let (Some(dr), Some(sr)) = (parse_reg16(d), parse_reg16(s)) {
                out.extend_from_slice(&[base | 1, 0xC0 | ((sr as u8) << 3) | (dr as u8)]);
            } else if let Some(dr) = parse_reg8(d) {
                if let Some(mem) = parse_mem_operand(s, syms, var_syms, pc, allow_unresolved, &mut note)? {
                    out.push(base | 2);
                    push_modrm(&mut out, dr as u8, &mem);
                } else {
                    let imm = eval(s, &mut note)? as u8;
                    out.extend_from_slice(&[0x80, 0xC0 | (alu_idx << 3) | (dr as u8), imm]);
                }
            } else if let Some(dr) = parse_reg16(d) {
                if let Some(mem) = parse_mem_operand(s, syms, var_syms, pc, allow_unresolved, &mut note)? {
                    out.push(base | 3);
                    push_modrm(&mut out, dr as u8, &mem);
                } else {
                    let imm = eval(s, &mut note)? as u16;
                    out.extend_from_slice(&[0x81, 0xC0 | (alu_idx << 3) | (dr as u8)]);
                    out.extend_from_slice(&imm.to_le_bytes());
                }
            } else if let Some(mem) = parse_mem_operand(d, syms, var_syms, pc, allow_unresolved, &mut note)? {
                if let Some(sr) = parse_reg8(s) {
                    out.push(base);
                    push_modrm(&mut out, sr as u8, &mem);
                } else if let Some(sr) = parse_reg16(s) {
                    out.push(base | 1);
                    push_modrm(&mut out, sr as u8, &mem);
                } else {
                    let imm = eval(s, &mut note)?;
                    if mem.size_hint == SizeHint::Word {
                        out.push(0x81);
                        push_modrm(&mut out, alu_idx, &mem);
                        out.extend_from_slice(&(imm as u16).to_le_bytes());
                    } else {
                        out.push(0x80);
                        push_modrm(&mut out, alu_idx, &mem);
                        out.push((imm & 0xFF) as u8);
                    }
                }
            } else {
                return Err(format!("Unsupported {} operands '{}, {}'", m, d, s));
            }
        }
        "TEST" => {
            if ops.len() != 2 {
                return Err("TEST requires 2 operands".into());
            }
            let d = ops[0].trim();
            let s = ops[1].trim();
            if let (Some(dr), Some(sr)) = (parse_reg8(d), parse_reg8(s)) {
                out.extend_from_slice(&[0x84, 0xC0 | ((sr as u8) << 3) | (dr as u8)]);
            } else if let (Some(dr), Some(sr)) = (parse_reg16(d), parse_reg16(s)) {
                out.extend_from_slice(&[0x85, 0xC0 | ((sr as u8) << 3) | (dr as u8)]);
            } else if let Some(dr) = parse_reg8(d) {
                let imm = eval(s, &mut note)? as u8;
                out.extend_from_slice(&[0xF6, 0xC0 | (dr as u8), imm]);
            } else if let Some(dr) = parse_reg16(d) {
                let imm = eval(s, &mut note)? as u16;
                out.extend_from_slice(&[0xF7, 0xC0 | (dr as u8)]);
                out.extend_from_slice(&imm.to_le_bytes());
            } else {
                return Err("Unsupported TEST operands".into());
            }
        }
        _ => return Err(format!("Unsupported 8086 instruction '{}'", m)),
    }

    if !allow_unresolved {
        if let Some(msg) = note {
            warnings.push(Diagnostic {
                line: stmt.line,
                message: msg,
                is_warning: true,
            });
        }
    }
    Ok(out)
}

pub fn assemble_8086(source: &str) -> Assemble8086Result {
    let mut syms: HashMap<String, i64> = HashMap::new();
    syms.insert("@DATA".to_string(), 0);
    let mut var_syms: HashMap<String, bool> = HashMap::new();
    let mut stmts = Vec::new();
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let mut pc: u16 = 0x1000;
    let mut first_org: Option<u16> = None;
    let mut entry: Option<u16> = None;
    let mut in_data_seg = false;
    let mut dummy_warn = Vec::new();

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let clean = strip_comment(raw_line).trim();
        if clean.is_empty() {
            continue;
        }

        let mut rest = clean;
        let mut label: Option<String> = None;
        if let Some(colon_pos) = rest.find(':') {
            let prefix = rest[..colon_pos].trim();
            if !prefix.is_empty()
                && !prefix.contains('\'')
                && !prefix.contains('"')
                && !prefix.contains(char::is_whitespace)
            {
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

        let mut parts = rest.splitn(2, char::is_whitespace);
        let first_tok = parts.next().unwrap_or("").trim();
        let after_first = parts.next().unwrap_or("").trim();

        // Check "<NAME> EQU <EXPR>" or "<NAME> SEGMENT" / "ENDS" / "DB" / "DW" / "PROC"
        if !after_first.is_empty() {
            let mut sub = after_first.splitn(2, char::is_whitespace);
            let second_tok = sub.next().unwrap_or("").trim();
            let rest2 = sub.next().unwrap_or("").trim();
            if second_tok.eq_ignore_ascii_case("EQU") {
                let mut note = None;
                match eval_expr(rest2, &syms, pc, false, &mut note) {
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
            if second_tok.eq_ignore_ascii_case("SEGMENT") {
                let seg_name = first_tok.to_ascii_uppercase();
                syms.insert(seg_name.clone(), 0);
                in_data_seg = seg_name == "DATA";
                if in_data_seg && first_org.is_none() {
                    pc = 0x0200;
                }
                continue;
            }
            if second_tok.eq_ignore_ascii_case("ENDS") {
                if in_data_seg {
                    in_data_seg = false;
                    pc = 0x1000;
                }
                continue;
            }
            if second_tok.eq_ignore_ascii_case("PROC") || second_tok.eq_ignore_ascii_case("ENDP") {
                if second_tok.eq_ignore_ascii_case("PROC") {
                    syms.insert(first_tok.to_ascii_uppercase(), pc as i64);
                }
                continue;
            }
            if (second_tok.eq_ignore_ascii_case("DB") || second_tok.eq_ignore_ascii_case("DW"))
                && !is_8086_mnemonic(first_tok)
            {
                let sym_name = first_tok.to_ascii_uppercase();
                syms.insert(sym_name.clone(), pc as i64);
                var_syms.insert(sym_name, true);
                let mnem = second_tok.to_ascii_uppercase();
                let parsed = ParsedLine8086 {
                    line: line_no,
                    raw: raw_line.to_string(),
                    mnemonic: mnem,
                    operands: vec![],
                    raw_rest: rest2.to_string(),
                    addr: pc,
                    is_data_only: true,
                };
                match encode_8086_stmt(&parsed, &syms, &var_syms, true, &mut dummy_warn) {
                    Ok(b) => {
                        pc = pc.wrapping_add(b.len() as u16);
                        stmts.push(parsed);
                    }
                    Err(e) => errors.push(Diagnostic {
                        line: line_no,
                        message: e,
                        is_warning: false,
                    }),
                }
                continue;
            }
        }

        let mnem = first_tok.to_ascii_uppercase();
        if mnem == "ASSUME" {
            continue;
        }
        if mnem == "END" {
            if !after_first.is_empty() {
                if let Some(&v) = syms.get(&after_first.to_ascii_uppercase()) {
                    entry = Some(v as u16);
                }
            }
            break;
        }
        if mnem == "ORG" {
            let mut note = None;
            match eval_expr(after_first, &syms, pc, false, &mut note) {
                Ok(v) => {
                    pc = (v & 0xFFFF) as u16;
                    if first_org.is_none() && !in_data_seg {
                        first_org = Some(pc);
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

        if let Some(lbl) = label {
            syms.insert(lbl, pc as i64);
        }

        if mnem == "DB" || mnem == "DW" {
            let parsed = ParsedLine8086 {
                line: line_no,
                raw: raw_line.to_string(),
                mnemonic: mnem,
                operands: vec![],
                raw_rest: after_first.to_string(),
                addr: pc,
                is_data_only: true,
            };
            match encode_8086_stmt(&parsed, &syms, &var_syms, true, &mut dummy_warn) {
                Ok(b) => {
                    pc = pc.wrapping_add(b.len() as u16);
                    stmts.push(parsed);
                }
                Err(e) => errors.push(Diagnostic {
                    line: line_no,
                    message: e,
                    is_warning: false,
                }),
            }
            continue;
        }

        if !in_data_seg && entry.is_none() {
            entry = Some(pc);
        }

        let operands = split_operands(after_first);
        let parsed = ParsedLine8086 {
            line: line_no,
            raw: raw_line.to_string(),
            mnemonic: mnem,
            operands,
            raw_rest: after_first.to_string(),
            addr: pc,
            is_data_only: false,
        };
        match encode_8086_stmt(&parsed, &syms, &var_syms, true, &mut dummy_warn) {
            Ok(b) => {
                pc = pc.wrapping_add(b.len() as u16);
                stmts.push(parsed);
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
        match encode_8086_stmt(stmt, &syms, &var_syms, false, &mut warnings) {
            Ok(code) => {
                if !stmt.is_data_only && first_code_addr.is_none() {
                    first_code_addr = Some(stmt.addr);
                }
                if !stmt.is_data_only {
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

    let origin = first_org.or(first_code_addr).unwrap_or(0x1000);
    let final_entry = entry.or(first_code_addr).unwrap_or(origin);
    let intel_hex = crate::sim::cpu8051::assembler::format_intel_hex(&bytes);

    Assemble8086Result {
        bytes,
        origin,
        entry: final_entry,
        data_seg: 0x0000,
        line_to_addr,
        addr_to_line,
        listings,
        warnings,
        errors,
        intel_hex,
    }
}
