//! NeuGI EVAL-ID scorer. Rust standard library only, no downloads, no network.
//!
//! Usage:
//!   cargo run --release -- check data/seed_tasks.jsonl
//!   cargo run --release -- score data/seed_tasks.jsonl results/sample_predictions_atom_proven.jsonl
//!   cargo run --release -- wer references.jsonl hypotheses.jsonl
//!
//! A text task passes only if every must_include is present, no
//! must_not_include is present, every expected number appears (Indonesian
//! thousand separators understood), and max_words is respected. This is a
//! floor check, not a quality judgment: human adjudication stays in the
//! protocol (PROTOCOL.md section 6).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::process::exit;

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }
    fn as_num(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self { bytes: s.as_bytes(), pos: 0 }
    }
    fn ws(&mut self) {
        while self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r') {
            self.pos += 1;
        }
    }
    fn peek(&self) -> Result<u8, String> {
        self.bytes.get(self.pos).copied().ok_or_else(|| "unexpected end".to_string())
    }
    fn expect(&mut self, b: u8) -> Result<(), String> {
        self.ws();
        if self.peek()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("expected {} at {}", b as char, self.pos))
        }
    }
    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.peek()? {
            b'{' => {
                self.pos += 1;
                let mut pairs = Vec::new();
                self.ws();
                if self.peek()? == b'}' {
                    self.pos += 1;
                    return Ok(Json::Obj(pairs));
                }
                loop {
                    let key = match self.value()? {
                        Json::Str(s) => s,
                        _ => return Err("object key must be string".into()),
                    };
                    self.expect(b':')?;
                    let val = self.value()?;
                    pairs.push((key, val));
                    self.ws();
                    match self.peek()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Json::Obj(pairs));
                        }
                        c => return Err(format!("unexpected {} in object", c as char)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut items = Vec::new();
                self.ws();
                if self.peek()? == b']' {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                loop {
                    items.push(self.value()?);
                    self.ws();
                    match self.peek()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Json::Arr(items));
                        }
                        c => return Err(format!("unexpected {} in array", c as char)),
                    }
                }
            }
            b'"' => Ok(Json::Str(self.string()?)),
            b't' => self.lit("true", Json::Bool(true)),
            b'f' => self.lit("false", Json::Bool(false)),
            b'n' => self.lit("null", Json::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, word: &str, val: Json) -> Result<Json, String> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(val)
        } else {
            Err(format!("invalid literal at {}", self.pos))
        }
    }
    fn number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|e| e.to_string())?;
        text.parse::<f64>().map(Json::Num).map_err(|e| e.to_string())
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.pos + 4 > self.bytes.len() {
            return Err("bad unicode escape".into());
        }
        let text = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4]).map_err(|e| e.to_string())?;
        self.pos += 4;
        u32::from_str_radix(text, 16).map_err(|e| e.to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let b = self.peek()?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.peek()?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let mut cp = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cp) {
                                // Surrogate pair.
                                if self.bytes[self.pos..].starts_with(b"\\u") {
                                    self.pos += 2;
                                    let lo = self.hex4()?;
                                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                }
                            }
                            out.push(char::from_u32(cp).ok_or("bad codepoint")?);
                        }
                        _ => return Err("bad escape".into()),
                    }
                }
                _ => {
                    // Reassemble one UTF-8 scalar from the raw bytes.
                    let start = self.pos - 1;
                    let mut end = self.pos;
                    while end < self.bytes.len() && (self.bytes[end] & 0xC0) == 0x80 {
                        end += 1;
                    }
                    let s = std::str::from_utf8(&self.bytes[start..end]).map_err(|e| e.to_string())?;
                    out.push_str(s);
                    self.pos = end;
                }
            }
        }
    }
}

fn load(path: &str) -> Vec<Json> {
    let text = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        exit(1);
    });
    let mut rows = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut parser = Parser::new(line);
        match parser.value() {
            Ok(v) => rows.push(v),
            Err(e) => {
                eprintln!("{path}:{}: invalid JSON: {e}", n + 1);
                exit(1);
            }
        }
    }
    rows
}

const REGISTERS: [&str; 3] = ["code_switch_id_en", "formal_id", "jaksel"];

fn field<'a>(row: &'a Json, key: &str) -> &'a str {
    row.get(key).and_then(Json::as_str).unwrap_or("")
}

fn check(tasks: &[Json]) {
    let mut ids = HashSet::new();
    let mut registers: BTreeMap<String, usize> = BTreeMap::new();
    let mut categories: BTreeMap<String, usize> = BTreeMap::new();
    for t in tasks {
        for k in ["id", "track", "register", "category", "prompt", "expected", "source"] {
            if t.get(k).is_none() {
                eprintln!("{}: missing field {k}", if field(t, "id").is_empty() { "?" } else { field(t, "id") });
                exit(1);
            }
        }
        let id = field(t, "id");
        if !ids.insert(id.to_string()) {
            eprintln!("duplicate id {id}");
            exit(1);
        }
        let register = field(t, "register");
        if !REGISTERS.contains(&register) {
            eprintln!("{id}: unknown register {register}");
            exit(1);
        }
        *registers.entry(register.to_string()).or_default() += 1;
        *categories.entry(field(t, "category").to_string()).or_default() += 1;
    }
    let fmt = |m: &BTreeMap<String, usize>| {
        m.iter().map(|(k, v)| format!("'{k}': {v}")).collect::<Vec<_>>().join(", ")
    };
    println!("OK {} tasks; registers={{{}}}; categories={{{}}}", tasks.len(), fmt(&registers), fmt(&categories));
}

/// Numbers with Indonesian separators: 1.076.530 / 10.000 / 14,5 / 455000.
fn numbers_in(text: &str) -> Vec<f64> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == ',') {
                i += 1;
            }
            let mut tok: String = chars[start..i].iter().collect();
            while tok.ends_with('.') || tok.ends_with(',') {
                tok.pop();
            }
            if let Some(v) = parse_id_number(&tok) {
                out.push(v);
            }
        } else {
            i += 1;
        }
    }
    out
}

fn parse_id_number(tok: &str) -> Option<f64> {
    if tok.is_empty() {
        return None;
    }
    // 1.076.530 or 1.076.530,25 : dot groups of three, optional comma decimal.
    let (int_part, frac) = match tok.split_once(',') {
        Some((a, b)) if !b.contains('.') && !b.contains(',') => (a, Some(b)),
        _ => (tok, None),
    };
    if int_part.contains('.') {
        let groups: Vec<&str> = int_part.split('.').collect();
        let grouped = groups[0].len() >= 1
            && groups[0].len() <= 3
            && groups[1..].iter().all(|g| g.len() == 3 && g.chars().all(|c| c.is_ascii_digit()));
        if grouped {
            let joined = groups.concat();
            let text = match frac {
                Some(f) => format!("{joined}.{f}"),
                None => joined,
            };
            return text.parse().ok();
        }
        if frac.is_some() {
            return None;
        }
        return tok.parse().ok();
    }
    match frac {
        Some(f) => format!("{int_part}.{f}").parse().ok(),
        None => tok.parse().ok(),
    }
}

fn score(tasks: &[Json], preds: &[Json]) {
    let by_id: HashMap<&str, &Json> = preds.iter().map(|p| (field(p, "id"), p)).collect();
    let mut passed = 0usize;
    let mut rows: Vec<(String, String, String, String)> = Vec::new();
    for t in tasks {
        let id = field(t, "id");
        let register = field(t, "register");
        let Some(p) = by_id.get(id) else {
            rows.push((id.into(), register.into(), "MISSING".into(), String::new()));
            continue;
        };
        let out = field(p, "output");
        let low = out.to_lowercase();
        let expected = t.get("expected").cloned().unwrap_or(Json::Null);
        let mut fails: Vec<String> = Vec::new();
        if let Some(items) = expected.get("must_include").and_then(Json::as_arr) {
            for s in items.iter().filter_map(Json::as_str) {
                if !low.contains(&s.to_lowercase()) {
                    fails.push(format!("missing:{s}"));
                }
            }
        }
        if let Some(items) = expected.get("must_not_include").and_then(Json::as_arr) {
            for s in items.iter().filter_map(Json::as_str) {
                if low.contains(&s.to_lowercase()) {
                    fails.push(format!("forbidden:{s}"));
                }
            }
        }
        let nums = numbers_in(out);
        if let Some(items) = expected.get("numeric").and_then(Json::as_arr) {
            for n in items {
                if let Some(value) = n.get("value").and_then(Json::as_num) {
                    if !nums.iter().any(|x| (x - value).abs() < 0.51) {
                        fails.push(format!("number:{}", fmt_num(value)));
                    }
                }
            }
        }
        if let Some(max_words) = expected.get("max_words").and_then(Json::as_num) {
            let words = out.split_whitespace().count();
            if max_words > 0.0 && words > max_words as usize {
                fails.push(format!("words:{words}>{}", max_words as usize));
            }
        }
        let ok = fails.is_empty();
        if ok {
            passed += 1;
        }
        rows.push((id.into(), register.into(), if ok { "PASS".into() } else { "FAIL".into() }, fails.join(";")));
    }
    for r in &rows {
        println!("{}\t{}\t{}\t{}", r.0, r.1, r.2, r.3);
    }
    for reg in REGISTERS {
        let sub: Vec<_> = rows.iter().filter(|r| r.1 == reg).collect();
        println!("{reg}: {}/{}", sub.iter().filter(|r| r.2 == "PASS").count(), sub.len());
    }
    println!("TOTAL: {passed}/{}", tasks.len());
}

fn fmt_num(v: f64) -> String {
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn norm_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '_' || c.is_whitespace() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

fn wer(ref_words: &[String], hyp_words: &[String]) -> (usize, usize) {
    let (r, h) = (ref_words.len(), hyp_words.len());
    let mut d = vec![vec![0usize; h + 1]; r + 1];
    for i in 0..=r {
        d[i][0] = i;
    }
    for j in 0..=h {
        d[0][j] = j;
    }
    for i in 1..=r {
        for j in 1..=h {
            d[i][j] = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + usize::from(ref_words[i - 1] != hyp_words[j - 1]));
        }
    }
    (d[r][h], r)
}

fn wer_cmd(refs: &[Json], hyps: &[Json]) {
    let by_id: HashMap<&str, &Json> = hyps.iter().map(|h| (field(h, "id"), h)).collect();
    let (mut errs, mut words) = (0usize, 0usize);
    for r in refs {
        let id = field(r, "id");
        let Some(h) = by_id.get(id) else {
            println!("{id}\tMISSING");
            continue;
        };
        let (e, w) = wer(&norm_words(field(r, "text")), &norm_words(field(h, "text")));
        errs += e;
        words += w;
        if w > 0 {
            println!("{id}\terrors={e}\tref_words={w}\twer={:.4}", e as f64 / w as f64);
        } else {
            println!("{id}\tsilence");
        }
    }
    if words > 0 {
        println!(
            "CORPUS WER: {errs}/{words} = {:.4} (silence utterances excluded; report false-alarm rate separately)",
            errs as f64 / words as f64
        );
    }
}

fn usage() -> ! {
    eprintln!(
        "NeuGI EVAL-ID scorer. Rust standard library only, no downloads, no network.\n\nUsage:\n  cargo run --release -- check data/seed_tasks.jsonl\n  cargo run --release -- score data/seed_tasks.jsonl results/sample_predictions_atom_proven.jsonl\n  cargo run --release -- wer references.jsonl hypotheses.jsonl"
    );
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("check") if args.len() == 3 => check(&load(&args[2])),
        Some("score") if args.len() == 4 => score(&load(&args[2]), &load(&args[3])),
        Some("wer") if args.len() == 4 => wer_cmd(&load(&args[2]), &load(&args[3])),
        _ => usage(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indonesian_numbers() {
        assert_eq!(numbers_in("Rp1.076.530 dan 10.000 dan 14,5 dan 455000"), vec![1076530.0, 10000.0, 14.5, 455000.0]);
    }

    #[test]
    fn json_round_trip_shape() {
        let mut p = Parser::new(r#"{"id":"x","expected":{"numeric":[{"value":180}]},"ok":true}"#);
        let v = p.value().unwrap();
        assert_eq!(field(&v, "id"), "x");
        assert_eq!(v.get("expected").unwrap().get("numeric").unwrap().as_arr().unwrap().len(), 1);
    }

    #[test]
    fn wer_basic() {
        let (e, w) = wer(&norm_words("stok akhir 180 pcs"), &norm_words("stok akhir 180"));
        assert_eq!((e, w), (1, 4));
    }

    #[test]
    fn seed_shape() {
        let tasks = load("data/seed_tasks.jsonl");
        assert_eq!(tasks.len(), 30);
        for reg in REGISTERS {
            assert_eq!(tasks.iter().filter(|t| field(t, "register") == reg).count(), 10);
        }
    }
}
