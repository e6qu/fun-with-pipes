//! Interpreter implementations of the standard library primitives (lists,
//! strings, collections, bytes and console IO).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::rc::{Rc, Weak};
use std::sync::OnceLock;

use crate::interp::{arith, checked_int, wrapping, Ctl, Interp, Op, R};
use crate::ir::MT;
use crate::value::*;

fn some(v: Value) -> Value {
    Value::data(1, vec![v])
}

fn none() -> Value {
    Value::nullary(0)
}

fn opt(v: Option<Value>) -> Value {
    v.map(some).unwrap_or_else(none)
}

fn int(v: &Value) -> i64 {
    v.as_i128().unwrap_or(0) as i64
}

// Counts clamp to the host index range before conversion, matching fwp_count_arg.
fn count_arg(v: &Value) -> usize {
    (int(v).max(0) as u64).min(usize::MAX as u64) as usize
}

fn iterate_count(v: &Value) -> R<usize> {
    let count = count_arg(v);
    if count >= usize::MAX / std::mem::size_of::<u64>() {
        return trap("iterate too large");
    }
    Ok(count)
}

// Match the native length/header/V-slot overflow limit before allocating or
// invoking a generator callback. Negative counts retain their empty result.
fn array_count(v: &Value) -> R<usize> {
    let count = int(v).max(0) as u64;
    let limit = (usize::MAX - std::mem::size_of::<u64>()) / std::mem::size_of::<u64>();
    if count > limit as u64 {
        return trap("array too large");
    }
    Ok(count as usize)
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn inner(mt: &MT) -> MT {
    match mt {
        MT::Con(_, args) if !args.is_empty() => args[0].clone(),
        _ => MT::unit(),
    }
}

fn trap<T>(msg: impl Into<String>) -> R<T> {
    Err(Ctl::Trap(msg.into()))
}

/// The starts and the length of two ranges of one array, after checking that
/// they lie in it and do not partly overlap.
fn array_ranges(name: &str, ranges: &[Value], length: usize) -> R<(usize, usize, usize)> {
    let [from, to, count] = [0, 1, 2].map(|i| i128::from(int(&ranges[i])));
    if from < 0 || to < 0 || count < 0 || from.max(to) + count > length as i128 {
        return trap(format!("{name}: a range is outside the array"));
    }
    if from != to && (from - to).abs() < count {
        return trap(format!("{name}: the ranges overlap"));
    }
    Ok((from as usize, to as usize, count as usize))
}

/// `[+-]?[0-9]+`
pub fn valid_int(s: &str) -> bool {
    let d = s.strip_prefix(['+', '-']).unwrap_or(s);
    !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())
}

/// `parse-float`'s non-finite values, in any case: `nan`, and `inf` or
/// `infinity` with an optional sign (`show` writes `NaN`, `inf`, `-inf`).
fn special_float(s: &str) -> Option<f64> {
    let (neg, rest) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    if rest.eq_ignore_ascii_case("inf") || rest.eq_ignore_ascii_case("infinity") {
        Some(if neg {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        })
    } else if s.eq_ignore_ascii_case("nan") {
        Some(f64::NAN)
    } else {
        None
    }
}

/// `[+-]?(digits(.digits?)?|.digits)([eE][+-]?digits)?`
pub fn valid_float(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let int_digits = i - start;
    let mut frac_digits = 0;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let fs = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        frac_digits = i - fs;
    }
    if int_digits == 0 && frac_digits == 0 {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let es = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == es {
            return false;
        }
    }
    i == b.len()
}

/// Split into lines like Rust's `str::lines` (no trailing empty line, `\r`
/// before `\n` removed).
pub fn split_lines(s: &str) -> Vec<String> {
    s.lines().map(|l| l.to_string()).collect()
}

fn start_instant() -> &'static std::time::Instant {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now)
}

fn duration(ns: i64) -> Value {
    Value::tuple(vec![Value::I64(ns)])
}

fn unix_nanoseconds(time: std::time::SystemTime) -> R<i64> {
    let ns = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos() as i128,
        Err(before_epoch) => -(before_epoch.duration().as_nanos() as i128),
    };
    i64::try_from(ns).map_err(|_| Ctl::Trap("system time exceeds Duration range".into()))
}

impl<'p> Interp<'p> {
    /// Standard library primitives; `None` if `sym` is not one of them.
    pub(crate) fn prim_std(
        &mut self,
        sym: &str,
        a: &mut [Value],
        params: &[MT],
        result: &MT,
    ) -> Option<R<Value>> {
        // `Ok(None)`: not one of these primitives
        let r = (|| -> R<Option<Value>> {
            Ok(Some(match sym {
                // ----- lists
                "fold-right" => {
                    let f = a[0].clone();
                    let mut acc = a[1].clone();
                    for x in a[2].list_items().into_iter().rev() {
                        acc = self.apply(f.clone(), vec![x, acc])?;
                    }
                    acc
                }
                "sort-by" => {
                    let f = a[0].clone();
                    let mut keyed = Vec::new();
                    for x in a[1].list_items() {
                        keyed.push((self.apply(f.clone(), vec![x.clone()])?, x));
                    }
                    keyed.sort_by(|p, q| p.0.cmp(&q.0));
                    Value::list(keyed.into_iter().map(|p| p.1).collect())
                }
                "reverse" => {
                    let mut v = a[0].list_items();
                    v.reverse();
                    Value::list(v)
                }
                "append" => {
                    let mut v = a[1].list_items();
                    v.extend(a[0].list_items());
                    Value::list(v)
                }
                "flatten" => Value::list(
                    a[0].list_items()
                        .iter()
                        .flat_map(|l| l.list_items())
                        .collect(),
                ),
                "take" => {
                    let n = count_arg(&a[0]);
                    Value::list(a[1].list_items().into_iter().take(n).collect())
                }
                "drop" => {
                    let n = count_arg(&a[0]);
                    Value::list(a[1].list_items().into_iter().skip(n).collect())
                }
                "take-while" | "drop-while" => {
                    let f = a[0].clone();
                    let items = a[1].list_items();
                    let mut n = 0;
                    for x in &items {
                        if !self.apply(f.clone(), vec![x.clone()])?.as_bool() {
                            break;
                        }
                        n += 1;
                    }
                    if sym == "take-while" {
                        Value::list(items[..n].to_vec())
                    } else {
                        Value::list(items[n..].to_vec())
                    }
                }
                "zip" => {
                    let ys = a[0].list_items();
                    let xs = a[1].list_items();
                    Value::list(
                        xs.into_iter()
                            .zip(ys)
                            .map(|(x, y)| Value::tuple(vec![x, y]))
                            .collect(),
                    )
                }
                "zip-with" => {
                    let f = a[0].clone();
                    let ys = a[1].list_items();
                    let xs = a[2].list_items();
                    let mut out = Vec::new();
                    // data-last: the subject's element is the last argument,
                    // so `xs | zip-with sub ys` is x - y
                    for (x, y) in xs.into_iter().zip(ys) {
                        out.push(self.apply(f.clone(), vec![y, x])?);
                    }
                    Value::list(out)
                }
                "unzip" => {
                    let (mut l, mut r) = (Vec::new(), Vec::new());
                    for p in a[0].list_items() {
                        if let Value::Record(fs) = &p {
                            l.push(fs[0].clone());
                            r.push(fs[1].clone());
                        }
                    }
                    Value::tuple(vec![Value::list(l), Value::list(r)])
                }
                "range" | "array._range" | "set._range" => {
                    // `i < hi` before each step, so `i + 1` cannot overflow
                    if sym != "range" {
                        let lo = a[0].as_i128().unwrap();
                        let hi = a[1].as_i128().unwrap();
                        let count = (hi - lo).max(0) as u128;
                        let limit =
                            (usize::MAX - std::mem::size_of::<u64>()) / std::mem::size_of::<u64>();
                        if count > limit as u128 {
                            return trap(if sym == "array._range" {
                                "array too large"
                            } else {
                                "map too large"
                            });
                        }
                    }
                    let mut out = Vec::new();
                    if let (Value::U128(lo), Value::U128(hi)) = (&a[0], &a[1]) {
                        let mut i = *lo;
                        while i < *hi {
                            out.push(Value::U128(i));
                            i += 1;
                        }
                    } else {
                        let t = &params[0];
                        let (lo, hi) = (a[0].as_i128().unwrap(), a[1].as_i128().unwrap());
                        let mut i = lo;
                        while i < hi {
                            out.push(checked_int(t, i).unwrap());
                            i += 1;
                        }
                    }
                    if sym == "array._range" {
                        Value::Array(Rc::new(out))
                    } else if sym == "set._range" {
                        Value::Set(Rc::new(out.into_iter().collect()))
                    } else {
                        Value::list(out)
                    }
                }
                "repeat" => Value::list(vec![a[1].clone(); count_arg(&a[0])]),
                "nth" => {
                    let n = int(&a[0]);
                    opt(usize::try_from(n)
                        .ok()
                        .and_then(|index| a[1].list_items().into_iter().nth(index)))
                }
                "last" => {
                    let mut current = &a[0];
                    let mut last = None;
                    while let Value::Data(1, fields) = current {
                        last = Some(&fields[0]);
                        current = &fields[1];
                    }
                    opt(last.cloned())
                }
                "find" => {
                    let f = a[0].clone();
                    let mut found = None;
                    for x in a[1].list_items() {
                        if self.apply(f.clone(), vec![x.clone()])?.as_bool() {
                            found = Some(x);
                            break;
                        }
                    }
                    opt(found)
                }
                "index-of" => opt(a[1]
                    .list_items()
                    .iter()
                    .position(|x| fwp_eq(x, &a[0]))
                    .map(|i| Value::I64(i as i64))),
                "unique" => {
                    let mut seen = BTreeSet::new();
                    let mut out = Vec::new();
                    for x in a[0].list_items() {
                        if seen.insert(x.clone()) {
                            out.push(x);
                        }
                    }
                    Value::list(out)
                }
                "scan" => {
                    let f = a[0].clone();
                    let mut acc = a[1].clone();
                    let mut out = vec![acc.clone()];
                    for x in a[2].list_items() {
                        acc = self.apply(f.clone(), vec![acc, x])?;
                        out.push(acc.clone());
                    }
                    Value::list(out)
                }
                "chunks" => {
                    let n = int(&a[0]);
                    if n <= 0 {
                        return trap("chunks: size must be positive");
                    }
                    Value::list(
                        a[1].list_items()
                            .chunks(count_arg(&a[0]))
                            .map(|c| Value::list(c.to_vec()))
                            .collect(),
                    )
                }
                "iterate" => {
                    let n = iterate_count(&a[0])?;
                    let f = a[1].clone();
                    let mut x = a[2].clone();
                    let mut out = Vec::new();
                    for i in 0..n {
                        out.push(x.clone());
                        if i + 1 < n {
                            x = self.apply(f.clone(), vec![x])?;
                        }
                    }
                    Value::list(out)
                }
                "list._iterate-last" => {
                    let n = iterate_count(&a[0])?;
                    let f = a[1].clone();
                    let mut current = std::mem::replace(&mut a[2], Value::unit());
                    if n == 0 {
                        none()
                    } else {
                        for _ in 1..n {
                            current = self.apply(f.clone(), vec![current])?;
                        }
                        some(current)
                    }
                }
                // ----- strings
                "trim-start" => {
                    Value::str(a[0].as_str().trim_start_matches([' ', '\t', '\n', '\r']))
                }
                "trim-end" => Value::str(a[0].as_str().trim_end_matches([' ', '\t', '\n', '\r'])),
                "string.length" => Value::I64(a[0].as_str().chars().count() as i64),
                "string.byte-length" => Value::I64(a[0].as_str().len() as i64),
                "string.chars" => Value::list(
                    a[0].as_str()
                        .chars()
                        .map(|c| Value::str(&c.to_string()))
                        .collect(),
                ),
                "split" => {
                    let (sep, s) = (a[0].as_str(), a[1].as_str());
                    if sep.is_empty() {
                        Value::list(s.chars().map(|c| Value::str(&c.to_string())).collect())
                    } else {
                        Value::list(s.split(sep).map(Value::str).collect())
                    }
                }
                "join" => {
                    let parts: Vec<String> = a[1]
                        .list_items()
                        .iter()
                        .map(|p| p.as_str().to_string())
                        .collect();
                    Value::str(&parts.join(a[0].as_str()))
                }
                "lines" => Value::list(
                    split_lines(a[0].as_str())
                        .iter()
                        .map(|l| Value::str(l))
                        .collect(),
                ),
                "words" => Value::list(
                    a[0].as_str()
                        .split([' ', '\t', '\n', '\r'])
                        .filter(|w| !w.is_empty())
                        .map(Value::str)
                        .collect(),
                ),
                "string.contains" => Value::bool(a[1].as_str().contains(a[0].as_str())),
                "starts-with" => Value::bool(a[1].as_str().starts_with(a[0].as_str())),
                "ends-with" => Value::bool(a[1].as_str().ends_with(a[0].as_str())),
                "replace" => {
                    let (from, to, s) = (a[0].as_str(), a[1].as_str(), a[2].as_str());
                    if from.is_empty() {
                        Value::str(s)
                    } else {
                        Value::str(&s.replace(from, to))
                    }
                }
                "string.repeat" => Value::str(&a[1].as_str().repeat(count_arg(&a[0]))),
                "string.reverse" => Value::str(&a[0].as_str().chars().rev().collect::<String>()),
                "string.slice" => {
                    let cs = chars(a[2].as_str());
                    let start = count_arg(&a[0]).min(cs.len());
                    let len = count_arg(&a[1]).min(cs.len() - start);
                    let end = start + len;
                    Value::str(&cs[start..end].iter().collect::<String>())
                }
                "string.find" => {
                    let (needle, s) = (a[0].as_str(), a[1].as_str());
                    opt(s
                        .find(needle)
                        .map(|byte| Value::I64(s[..byte].chars().count() as i64)))
                }
                "pad-left" | "pad-right" => {
                    let n = count_arg(&a[0]);
                    let fill = a[1].as_str().chars().next();
                    let s = a[2].as_str();
                    let len = s.chars().count();
                    match fill {
                        Some(c) if len < n => {
                            let pad: String = std::iter::repeat_n(c, n - len).collect();
                            if sym == "pad-left" {
                                Value::str(&format!("{}{}", pad, s))
                            } else {
                                Value::str(&format!("{}{}", s, pad))
                            }
                        }
                        _ => Value::str(s),
                    }
                }
                "string.codepoints" => Value::list(
                    a[0].as_str()
                        .chars()
                        .map(|c| Value::U32(c as u32))
                        .collect(),
                ),
                "string.from-codepoints" => {
                    let mut s = String::new();
                    let mut ok = true;
                    for c in a[0].list_items() {
                        match char::from_u32(c.as_i128().unwrap_or(-1) as u32) {
                            Some(ch) => s.push(ch),
                            None => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    opt(ok.then(|| Value::str(&s)))
                }
                "string.to-bytes" => Value::Bytes(Rc::from(a[0].as_str().as_bytes())),
                "string.from-bytes" => match &a[0] {
                    Value::Bytes(b) => opt(std::str::from_utf8(b).ok().map(Value::str)),
                    _ => none(),
                },
                "parse-int" => {
                    let s = a[0].as_str();
                    let t = inner(result);
                    if !valid_int(s) {
                        none()
                    } else if let Ok(x) = s.parse::<i128>() {
                        opt(checked_int(&t, x))
                    } else if let Ok(x) = s.trim_start_matches('+').parse::<u128>() {
                        opt((t == MT::con("std::U128")).then_some(Value::U128(x)))
                    } else {
                        none()
                    }
                }
                "parse-float" => {
                    let s = a[0].as_str();
                    let t = inner(result);
                    if let Some(x) = special_float(s) {
                        let text = if x.is_nan() {
                            "NaN"
                        } else if x.is_sign_negative() {
                            "-inf"
                        } else {
                            "inf"
                        };
                        opt(crate::mono::float_value(&t, text))
                    } else if valid_float(s) {
                        opt(crate::mono::float_value(&t, s))
                    } else {
                        none()
                    }
                }

                "format" => {
                    let tmpl = a[0].as_str().to_string();
                    let mt = &params[1];
                    let parts: Vec<String> = match (&a[1], mt) {
                        (Value::Record(fs), MT::Record(ts)) if !ts.is_empty() => fs
                            .iter()
                            .zip(ts)
                            .map(|(v, (_, t))| display(v, t, self.prog, true))
                            .collect(),
                        (v, t) => vec![display(v, t, self.prog, true)],
                    };
                    let holes = format_placeholders(&tmpl);
                    if holes != parts.len() {
                        return trap(format!(
                            "format: placeholder count ({}) does not match value count ({}) in \"{}\"",
                            holes,
                            parts.len(),
                            tmpl
                        ));
                    }
                    let mut out = String::new();
                    let mut it = parts.into_iter();
                    let mut cs = tmpl.chars().peekable();
                    while let Some(c) = cs.next() {
                        match (c, cs.peek()) {
                            ('{', Some('{')) => {
                                cs.next();
                                out.push('{');
                            }
                            ('}', Some('}')) => {
                                cs.next();
                                out.push('}');
                            }
                            ('{', Some('}')) => {
                                cs.next();
                                match it.next() {
                                    Some(p) => out.push_str(&p),
                                    None => out.push_str("{}"),
                                }
                            }
                            _ => out.push(c),
                        }
                    }
                    Value::str(&out)
                }
                // ----- balanced ternary
                "trit.from-sign" => Value::Trit(int(&a[0]).signum() as i8),
                "trit.to-int" => Value::I64(a[0].as_i128().unwrap_or(0) as i64),
                "tint.to-int" => Value::I64(a[0].as_i128().unwrap_or(0) as i64),
                "tint.of-int" => opt(checked_int(&inner(result), int(&a[0]) as i128)),
                "tint.trits" => {
                    let w = nat_arg(&params[0]);
                    Value::list(
                        tint_digits(int(&a[0]), w)
                            .into_iter()
                            .map(Value::Trit)
                            .collect(),
                    )
                }
                "tint.from-trits" => {
                    let t = inner(result);
                    let items = a[0].list_items();
                    if items.len() as u64 > nat_arg(&t) {
                        none()
                    } else {
                        let v = items
                            .iter()
                            .fold(0i128, |acc, x| acc * 3 + x.as_i128().unwrap_or(0));
                        opt(checked_int(&t, v))
                    }
                }
                "trits.pack" => {
                    let ts: Vec<i64> = a[0]
                        .list_items()
                        .iter()
                        .map(|x| x.as_i128().unwrap_or(0) as i64)
                        .collect();
                    let mut out = Vec::new();
                    for chunk in ts.chunks(5) {
                        let mut b: u32 = 0;
                        for (k, t) in chunk.iter().enumerate() {
                            b += ((t + 1) as u32) * 3u32.pow(k as u32);
                        }
                        out.push(b as u8);
                    }
                    Value::Bytes(Rc::from(out))
                }
                "trits.unpack" => {
                    let bs = bytes(&a[1]);
                    // only trits the bytes hold: none past the end
                    let requested = int(&a[0]).max(0) as u64;
                    let n = if bs.len() as u64 <= requested / 5 {
                        bs.len() as u64 * 5
                    } else {
                        requested
                    };
                    let mut out = Vec::new();
                    for i in 0..n {
                        let byte = bs[(i / 5) as usize] as u32;
                        let d = (byte / 3u32.pow((i % 5) as u32)) % 3;
                        out.push(Value::Trit(d as i8 - 1));
                    }
                    Value::list(out)
                }
                // ----- portable SIMD (lanes in a one-field record)
                "simd.splat" => {
                    let n = nat_arg(result);
                    let stride = if matches!(a[0], Value::F128(_)) {
                        16
                    } else {
                        8
                    };
                    let limit = (usize::MAX - std::mem::size_of::<u64>()) / stride;
                    if n > limit as u64 {
                        return trap("array too large");
                    }
                    let n = n as usize;
                    Value::tuple(vec![Value::Array(Rc::new(vec![a[0].clone(); n]))])
                }
                "simd.from-array" => {
                    let n = nat_arg(&inner(result));
                    let v = arr(&a[0]);
                    opt((v.len() as u64 == n).then(|| Value::tuple(vec![Value::Array(v)])))
                }
                "simd.add" | "simd.sub" | "simd.mul" | "simd.div" | "simd.min" | "simd.max" => {
                    let (ys, xs) = (lanes(&a[0]), lanes(&a[1]));
                    let mut out = Vec::new();
                    for (x, y) in xs.iter().zip(ys.iter()) {
                        out.push(simd_lane(sym, x, y, &params[0])?);
                    }
                    Value::tuple(vec![Value::Array(Rc::new(out))])
                }
                "simd._splat-dot-f64" => {
                    let Value::U64(n) = &a[0] else {
                        return trap("internal: splat dot lane count is not U64");
                    };
                    if *n == 0 {
                        Value::F64(0.0)
                    } else {
                        let product = arith(Op::Mul, &a[2], &a[1], result)?;
                        let mut sum = product.clone();
                        for _ in 1..*n {
                            sum = arith(Op::Add, &sum, &product, result)?;
                        }
                        sum
                    }
                }
                "simd._dot-f64" => {
                    let (ys, xs) = (lanes(&a[0]), lanes(&a[1]));
                    // Keep an independent, materialized interpretation of the
                    // original multiply-then-sum rather than sharing native code.
                    let products = xs
                        .iter()
                        .zip(ys.iter())
                        .map(|(x, y)| arith(Op::Mul, x, y, result))
                        .collect::<R<Vec<_>>>()?;
                    let mut sum = products.first().cloned().unwrap_or(Value::F64(0.0));
                    for product in products.iter().skip(1) {
                        sum = arith(Op::Add, &sum, product, result)?;
                    }
                    sum
                }
                "simd.sum" => {
                    let xs = lanes(&a[0]);
                    let mut acc = match xs.first() {
                        Some(x) => x.clone(),
                        None => crate::interp::zero_of(result)?,
                    };
                    for x in xs.iter().skip(1) {
                        acc = if x.is_float() {
                            arith(Op::Add, &acc, x, result)?
                        } else {
                            wrapping(Op::Add, &acc, x)?
                        };
                    }
                    acc
                }
                "list.transpose" => {
                    let rows: Vec<Vec<Value>> =
                        a[0].list_items().iter().map(|r| r.list_items()).collect();
                    let nc = rows.iter().map(|r| r.len()).min().unwrap_or(0);
                    Value::list(
                        (0..nc)
                            .map(|j| Value::list(rows.iter().map(|r| r[j].clone()).collect()))
                            .collect(),
                    )
                }
                // ----- arrays
                "array.from-list" => Value::Array(Rc::new(a[0].list_items())),
                "array._of" => Value::Array(Rc::new(a.to_vec())),
                "array.to-list" => match &a[0] {
                    Value::Array(v) => Value::list(v.to_vec()),
                    _ => Value::list(vec![]),
                },
                "array.length" => Value::I64(arr(&a[0]).len() as i64),
                "array.get" => {
                    let i = int(&a[0]);
                    let v = arr(&a[1]);
                    opt(usize::try_from(i)
                        .ok()
                        .and_then(|index| v.get(index).cloned()))
                }
                // The loop has checked the position.
                "array._at" => arr(&a[1])[int(&a[0]) as usize].clone(),
                "bytes._at" => Value::U8(bytes(&a[1])[int(&a[0]) as usize]),
                "map._key-at" => map_entry(&a[1], int(&a[0]) as usize).0,
                "map._value-at" => map_entry(&a[1], int(&a[0]) as usize).1,
                "set._at" => set_element(&a[1], int(&a[0]) as usize),
                "array.set" => {
                    let i = int(&a[0]);
                    let v = arr(&a[2]);
                    if i < 0 || i as u64 >= v.len() as u64 {
                        none()
                    } else {
                        let mut v = v.to_vec();
                        v[i as usize] = a[1].clone();
                        some(Value::Array(Rc::new(v)))
                    }
                }
                "array.exchange" => {
                    let mut v = arr(&a[3]).to_vec();
                    let (from, to, count) = array_ranges(sym, &a[..3], v.len())?;
                    if from != to {
                        for k in 0..count {
                            v.swap(from + k, to + k);
                        }
                    }
                    Value::Array(Rc::new(v))
                }
                "array.update-from" => {
                    let f = a[0].clone();
                    let mut v = arr(&a[4]).to_vec();
                    let (from, to, count) = array_ranges(sym, &a[1..4], v.len())?;
                    for k in 0..count {
                        let (from, to) = (from + k, to + k);
                        v[to] = self.apply(f.clone(), vec![v[from].clone(), v[to].clone()])?;
                    }
                    Value::Array(Rc::new(v))
                }
                "array.push" => {
                    let mut v = arr(&a[1]).to_vec();
                    v.push(a[0].clone());
                    Value::Array(Rc::new(v))
                }
                "array.truncate" => {
                    let mut v = arr(&a[1]).to_vec();
                    v.truncate(count_arg(&a[0]));
                    Value::Array(Rc::new(v))
                }
                "array._checked-count" => Value::I64(array_count(&a[0])? as i64),
                "array.make" => Value::Array(Rc::new(vec![a[1].clone(); array_count(&a[0])?])),
                "array.generate" => {
                    let f = a[1].clone();
                    let mut out = Vec::new();
                    for i in 0..array_count(&a[0])? {
                        out.push(self.apply(f.clone(), vec![Value::I64(i as i64)])?);
                    }
                    Value::Array(Rc::new(out))
                }
                "array._map-list" => {
                    let f = a[0].clone();
                    let mut out = Vec::new();
                    for x in a[1].list_items() {
                        out.push(self.apply(f.clone(), vec![x])?);
                    }
                    Value::Array(Rc::new(out))
                }
                "array.map" => {
                    let f = a[0].clone();
                    let mut out = Vec::new();
                    for x in arr(&a[1]).iter() {
                        out.push(self.apply(f.clone(), vec![x.clone()])?);
                    }
                    Value::Array(Rc::new(out))
                }
                "array.zip-with" => {
                    let f = a[0].clone();
                    let mut out = Vec::new();
                    // `f y x`, like zip-with; stops at the shorter array
                    for (y, x) in arr(&a[1]).iter().zip(arr(&a[2]).iter()) {
                        out.push(self.apply(f.clone(), vec![y.clone(), x.clone()])?);
                    }
                    Value::Array(Rc::new(out))
                }
                "array.fold" => {
                    let f = a[0].clone();
                    let mut acc = a[1].clone();
                    for x in arr(&a[2]).iter() {
                        acc = self.apply(f.clone(), vec![acc, x.clone()])?;
                    }
                    acc
                }
                "array.fold-pairs" => {
                    let f = a[0].clone();
                    let mut acc = a[1].clone();
                    let (ys, xs) = (arr(&a[3]), arr(&a[6]));
                    let [i, j, count] = [2, 4, 5].map(|n| i128::from(int(&a[n])));
                    if i < 0
                        || j < 0
                        || count < 0
                        || i + count > xs.len() as i128
                        || j + count > ys.len() as i128
                    {
                        return trap("array.fold-pairs: a range is outside its array");
                    }
                    for k in 0..count {
                        let (x, y) = (&xs[(i + k) as usize], &ys[(j + k) as usize]);
                        acc = self.apply(f.clone(), vec![acc, y.clone(), x.clone()])?;
                    }
                    acc
                }
                "array.slice" => {
                    let v = arr(&a[2]);
                    let start = count_arg(&a[0]).min(v.len());
                    let end = start + count_arg(&a[1]).min(v.len() - start);
                    Value::Array(Rc::new(v[start..end].to_vec()))
                }
                "array.append" => {
                    let mut v = arr(&a[1]).to_vec();
                    v.extend(arr(&a[0]).iter().cloned());
                    Value::Array(Rc::new(v))
                }
                "array.sort" => {
                    let mut v = arr(&a[0]).to_vec();
                    v.sort();
                    Value::Array(Rc::new(v))
                }
                // ----- maps and sets
                "map.empty" => Value::Map(Rc::new(BTreeMap::new())),
                "set.empty" => Value::Set(Rc::new(BTreeSet::new())),
                "map.insert" => {
                    let mut m = map(&a[2]);
                    m.insert(a[0].clone(), a[1].clone());
                    Value::Map(Rc::new(m))
                }
                "map.get" => opt(map_ref(&a[1]).get(&a[0]).cloned()),
                "map.remove" => {
                    let mut m = map(&a[1]);
                    m.remove(&a[0]);
                    Value::Map(Rc::new(m))
                }
                "map.contains" => Value::bool(map_ref(&a[1]).contains_key(&a[0])),
                "map.size" => Value::I64(map_ref(&a[0]).len() as i64),
                "map.keys" => Value::list(map_ref(&a[0]).keys().cloned().collect()),
                "map.values" => Value::list(map_ref(&a[0]).values().cloned().collect()),
                "map.to-list" => Value::list(
                    map_ref(&a[0])
                        .iter()
                        .map(|(k, v)| Value::tuple(vec![k.clone(), v.clone()]))
                        .collect(),
                ),
                "map._map-list" | "set._map-list" | "map._map-range" | "set._map-range" => {
                    let callback = a[0].clone();
                    let mut values = Vec::new();
                    // Keep sorting/comparison after all original callbacks.
                    if sym.ends_with("-range") {
                        let (lo, hi) = (int(&a[1]), int(&a[2]));
                        let count = (hi as i128 - lo as i128).max(0) as u128;
                        if count >= (usize::MAX / std::mem::size_of::<u64>()) as u128 {
                            return trap("map too large");
                        }
                        for input in lo..hi {
                            values.push(self.apply(callback.clone(), vec![Value::I64(input)])?);
                        }
                    } else {
                        for input in a[1].list_items() {
                            values.push(self.apply(callback.clone(), vec![input])?);
                        }
                    }
                    if sym.starts_with("set.") {
                        Value::Set(Rc::new(values.into_iter().collect()))
                    } else {
                        let mut result = BTreeMap::new();
                        for value in values {
                            if let Value::Record(fields) = &value {
                                result.insert(fields[0].clone(), fields[1].clone());
                            }
                        }
                        Value::Map(Rc::new(result))
                    }
                }
                "map.from-list" => {
                    let mut m = BTreeMap::new();
                    for p in a[0].list_items() {
                        if let Value::Record(fs) = &p {
                            m.insert(fs[0].clone(), fs[1].clone());
                        }
                    }
                    Value::Map(Rc::new(m))
                }
                "map.update" => {
                    let mut m = map(&a[3]);
                    let cur = m.get(&a[0]).cloned().unwrap_or_else(|| a[2].clone());
                    let new = self.apply(a[1].clone(), vec![cur])?;
                    m.insert(a[0].clone(), new);
                    Value::Map(Rc::new(m))
                }
                "map.map-values" => {
                    let f = a[0].clone();
                    let mut out = BTreeMap::new();
                    for (k, v) in map_ref(&a[1]).iter() {
                        out.insert(k.clone(), self.apply(f.clone(), vec![v.clone()])?);
                    }
                    Value::Map(Rc::new(out))
                }
                "map.filter" => {
                    let mut out = BTreeMap::new();
                    for (k, v) in map_ref(&a[1]).iter() {
                        let entry = vec![k.clone(), v.clone()];
                        if self.apply(a[0].clone(), entry)?.as_bool() {
                            out.insert(k.clone(), v.clone());
                        }
                    }
                    Value::Map(Rc::new(out))
                }
                "map.merge-with" => {
                    let (other, this) = (map_ref(&a[1]), map_ref(&a[2]));
                    let mut out = (*this).clone();
                    for (k, y) in other.iter() {
                        let value = match this.get(k) {
                            Some(x) => self.apply(a[0].clone(), vec![y.clone(), x.clone()])?,
                            None => y.clone(),
                        };
                        out.insert(k.clone(), value);
                    }
                    Value::Map(Rc::new(out))
                }
                "set.insert" => {
                    let mut values = set(&a[1]).clone();
                    values.insert(a[0].clone());
                    Value::Set(Rc::new(values))
                }
                "set.remove" => {
                    let mut values = set(&a[1]).clone();
                    values.remove(&a[0]);
                    Value::Set(Rc::new(values))
                }
                "set.contains" => Value::bool(set(&a[1]).contains(&a[0])),
                "set.size" => Value::I64(set(&a[0]).len() as i64),
                "set.to-list" => Value::list(set(&a[0]).iter().cloned().collect()),
                "set.from-list" => Value::Set(Rc::new(a[0].list_items().into_iter().collect())),
                "set.union" | "set.intersect" | "set.diff" => {
                    let (other, this) = (set(&a[0]), set(&a[1]));
                    let values = match sym {
                        "set.union" => this.union(other).cloned().collect(),
                        "set.intersect" => this.intersection(other).cloned().collect(),
                        _ => this.difference(other).cloned().collect(),
                    };
                    Value::Set(Rc::new(values))
                }
                // ----- bytes
                "bytes.from-list" => Value::Bytes(Rc::from(
                    a[0].list_items()
                        .iter()
                        .map(|b| b.as_i128().unwrap_or(0) as u8)
                        .collect::<Vec<u8>>(),
                )),
                "bytes.to-list" => {
                    Value::list(bytes(&a[0]).iter().map(|b| Value::U8(*b)).collect())
                }
                "bytes.length" => Value::I64(bytes(&a[0]).len() as i64),
                "bytes.get" => {
                    let i = int(&a[0]);
                    let b = bytes(&a[1]);
                    opt(usize::try_from(i)
                        .ok()
                        .and_then(|index| b.get(index).map(|x| Value::U8(*x))))
                }
                "bytes.slice" => {
                    let b = bytes(&a[2]);
                    let start = count_arg(&a[0]).min(b.len());
                    let end = start + count_arg(&a[1]).min(b.len() - start);
                    Value::Bytes(Rc::from(&b[start..end]))
                }
                "bytes.append" => {
                    let mut v = bytes(&a[1]).to_vec();
                    v.extend_from_slice(&bytes(&a[0]));
                    Value::Bytes(Rc::from(v))
                }
                // ----- console, environment, time
                "write" => {
                    let s = a[0].as_str().to_string();
                    self.out
                        .lock()
                        .unwrap()
                        .write_all(s.as_bytes())
                        .map_err(|e| Ctl::Trap(e.to_string()))?;
                    Value::unit()
                }
                "eprint" => {
                    let _ = self.out.lock().unwrap().flush();
                    writeln!(self.err.lock().unwrap(), "{}", a[0].as_str())
                        .map_err(|e| Ctl::Trap(e.to_string()))?;
                    Value::unit()
                }
                "ewrite" => {
                    let _ = self.out.lock().unwrap().flush();
                    let mut err = self.err.lock().unwrap();
                    err.write_all(a[0].as_str().as_bytes())
                        .and_then(|()| err.flush())
                        .map_err(|e| Ctl::Trap(e.to_string()))?;
                    Value::unit()
                }
                "read-line" => {
                    let _ = self.out.lock().unwrap().flush();
                    match crate::sys::read_input_line()? {
                        None => none(),
                        Some(line) => some(Value::str(&lossy(&line))),
                    }
                }
                "read-all" | "read-lines" => {
                    let _ = self.out.lock().unwrap().flush();
                    let s = lossy(&crate::sys::read_input()?);
                    if sym == "read-all" {
                        Value::str(&s)
                    } else {
                        Value::list(split_lines(&s).iter().map(|l| Value::str(l)).collect())
                    }
                }
                "env.get" => {
                    opt(std::env::var_os(a[0].as_str()).map(|v| Value::str(&v.to_string_lossy())))
                }
                "time.monotonic" => duration(
                    i64::try_from(start_instant().elapsed().as_nanos())
                        .map_err(|_| Ctl::Trap("monotonic time exceeds Duration range".into()))?,
                ),
                "time.unix" => duration(unix_nanoseconds(std::time::SystemTime::now())?),
                _ => return Ok(None),
            }))
        })();
        r.transpose()
    }
}

fn nat_arg(mt: &MT) -> u64 {
    match mt {
        MT::Con(_, args) => args
            .iter()
            .find_map(|a| match a {
                MT::Nat(n) => Some(*n),
                _ => None,
            })
            .unwrap_or(0),
        _ => 0,
    }
}

/// Balanced ternary digits, most significant first.
fn tint_digits(mut v: i64, width: u64) -> Vec<i8> {
    let mut ds = Vec::new();
    for _ in 0..width {
        let r = v.rem_euclid(3);
        let (d, carry) = if r == 2 { (-1, 1) } else { (r as i8, 0) };
        ds.push(d);
        v = v.div_euclid(3) + carry;
    }
    ds.reverse();
    ds
}

fn lanes(v: &Value) -> Rc<Vec<Value>> {
    match v {
        Value::Record(fs) => arr(&fs[0]),
        _ => Rc::new(vec![]),
    }
}

/// One SIMD lane: `x` is the subject, `y` the argument (data-last).
fn simd_lane(sym: &str, x: &Value, y: &Value, vt: &MT) -> R<Value> {
    let elem = match vt {
        MT::Con(_, args) => args.get(1).cloned().unwrap_or(MT::unit()),
        _ => MT::unit(),
    };
    let float = x.is_float();
    Ok(match sym {
        "simd.add" if !float => wrapping(Op::Add, x, y)?,
        "simd.sub" if !float => wrapping(Op::Sub, x, y)?,
        "simd.mul" if !float => wrapping(Op::Mul, x, y)?,
        "simd.add" => arith(Op::Add, x, y, &elem)?,
        "simd.sub" => arith(Op::Sub, x, y, &elem)?,
        "simd.mul" => arith(Op::Mul, x, y, &elem)?,
        "simd.div" => arith(Op::Div, x, y, &elem)?,
        "simd.min" => {
            if y < x && !float
                || float && crate::interp::fwp_partial_cmp(y, x) == Some(std::cmp::Ordering::Less)
            {
                y.clone()
            } else {
                x.clone()
            }
        }
        _ => {
            if y > x && !float
                || float
                    && crate::interp::fwp_partial_cmp(y, x) == Some(std::cmp::Ordering::Greater)
            {
                y.clone()
            } else {
                x.clone()
            }
        }
    })
}

fn arr(v: &Value) -> Rc<Vec<Value>> {
    match v {
        Value::Array(a) => a.clone(),
        _ => Rc::new(vec![]),
    }
}

fn map(v: &Value) -> BTreeMap<Value, Value> {
    match v {
        Value::Map(m) => (**m).clone(),
        _ => BTreeMap::new(),
    }
}

thread_local! {
    /// Where the last positional reads of a map and a set were. A loop goes to
    /// the position beside it, so it does not count from the start each time.
    /// The weak references keep another collection from getting the address.
    static LAST_ENTRY: RefCell<Option<(Weak<BTreeMap<Value, Value>>, usize, Value)>> =
        const { RefCell::new(None) };
    static LAST_ELEMENT: RefCell<Option<(Weak<BTreeSet<Value>>, usize, Value)>> =
        const { RefCell::new(None) };
}

/// The entry at a position in key order, which is inside the map.
fn map_entry(v: &Value, position: usize) -> (Value, Value) {
    let Value::Map(map) = v else {
        panic!("expected map")
    };
    LAST_ENTRY.with(|last| {
        let mut last = last.borrow_mut();
        let near = last.as_ref().and_then(|(owner, at, key)| {
            let same = std::ptr::eq(owner.as_ptr(), Rc::as_ptr(map));
            match position as i64 - *at as i64 {
                skip @ 0..=1 if same => map.range(key..).nth(skip as usize),
                -1 if same => map.range(..key).next_back(),
                _ => None,
            }
        });
        let (key, value) = near
            .or_else(|| map.iter().nth(position))
            .expect("a position inside the map");
        *last = Some((Rc::downgrade(map), position, key.clone()));
        (key.clone(), value.clone())
    })
}

/// The element at a position in order, which is inside the set.
fn set_element(v: &Value, position: usize) -> Value {
    let Value::Set(set) = v else {
        panic!("expected set")
    };
    LAST_ELEMENT.with(|last| {
        let mut last = last.borrow_mut();
        let near = last.as_ref().and_then(|(owner, at, element)| {
            let same = std::ptr::eq(owner.as_ptr(), Rc::as_ptr(set));
            match position as i64 - *at as i64 {
                skip @ 0..=1 if same => set.range(element..).nth(skip as usize),
                -1 if same => set.range(..element).next_back(),
                _ => None,
            }
        });
        let element = near
            .or_else(|| set.iter().nth(position))
            .expect("a position inside the set");
        *last = Some((Rc::downgrade(set), position, element.clone()));
        element.clone()
    })
}

fn map_ref(v: &Value) -> Rc<BTreeMap<Value, Value>> {
    match v {
        Value::Map(m) => m.clone(),
        _ => Rc::new(BTreeMap::new()),
    }
}

fn bytes(v: &Value) -> Rc<[u8]> {
    match v {
        Value::Bytes(b) => b.clone(),
        _ => Rc::from(Vec::new()),
    }
}

/// The number of `{}` placeholders in a `format` template (`{{` and `}}`
/// are literal braces).
fn format_placeholders(tmpl: &str) -> usize {
    let b = tmpl.as_bytes();
    let (mut i, mut n) = (0, 0);
    while i < b.len() {
        if i + 1 < b.len() && matches!((b[i], b[i + 1]), (b'{', b'{') | (b'}', b'}')) {
            i += 2;
        } else if i + 1 < b.len() && b[i] == b'{' && b[i + 1] == b'}' {
            n += 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    n
}

fn set(value: &Value) -> &BTreeSet<Value> {
    let Value::Set(values) = value else {
        panic!("expected set")
    };
    values
}

#[cfg(test)]
mod clock_tests {
    use super::unix_nanoseconds;
    use crate::interp::Ctl;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn unix_clock_preserves_signed_nanoseconds_and_rejects_overflow() {
        // Windows SystemTime has 100 ns resolution. Use exact ticks on every host.
        for ns in [0, -100, 100, i64::MIN / 100 * 100, i64::MAX / 100 * 100] {
            let magnitude = Duration::from_nanos(ns.unsigned_abs());
            let time = if ns < 0 {
                UNIX_EPOCH - magnitude
            } else {
                UNIX_EPOCH + magnitude
            };
            assert!(matches!(unix_nanoseconds(time), Ok(actual) if actual == ns));
        }
        for time in [
            UNIX_EPOCH + Duration::from_nanos((i64::MAX as u64 / 100 + 1) * 100),
            UNIX_EPOCH - Duration::from_nanos((i64::MIN.unsigned_abs() / 100 + 1) * 100),
        ] {
            assert!(matches!(unix_nanoseconds(time), Err(Ctl::Trap(message))
                if message == "system time exceeds Duration range"));
        }
    }
}

#[cfg(test)]
mod count_tests {
    use super::*;
    use crate::ir::Program;
    use crate::softfloat::Binary128;

    #[test]
    fn wide_counts_and_indices_preserve_bounds_before_narrowing() {
        let program = Program::default();
        let mut interpreter = Interp::new(&program, Box::new(Vec::<u8>::new())).unwrap();
        let list = Value::list(vec![Value::I64(1), Value::I64(2), Value::I64(3)]);
        let array = Value::Array(Rc::new(vec![Value::I64(1), Value::I64(2), Value::I64(3)]));
        let bytes = Value::Bytes(Rc::from(&b"abc"[..]));
        for n in [
            u32::MAX as i64,
            u32::MAX as i64 + 1,
            u32::MAX as i64 + 2,
            i64::MAX,
        ] {
            for (symbol, mut arguments, expected) in [
                ("take", vec![Value::I64(n), list.clone()], list.clone()),
                (
                    "drop",
                    vec![Value::I64(n), list.clone()],
                    Value::list(vec![]),
                ),
                ("nth", vec![Value::I64(n), list.clone()], none()),
                (
                    "chunks",
                    vec![Value::I64(n), list.clone()],
                    Value::list(vec![list.clone()]),
                ),
                ("array.get", vec![Value::I64(n), array.clone()], none()),
                (
                    "array.set",
                    vec![Value::I64(n), Value::I64(9), array.clone()],
                    none(),
                ),
                ("bytes.get", vec![Value::I64(n), bytes.clone()], none()),
                (
                    "string.slice",
                    vec![Value::I64(1), Value::I64(n), Value::str("héllo")],
                    Value::str("éllo"),
                ),
                (
                    "string.slice",
                    vec![Value::I64(n), Value::I64(3), Value::str("héllo")],
                    Value::str(""),
                ),
                (
                    "bytes.slice",
                    vec![Value::I64(1), Value::I64(n), bytes.clone()],
                    Value::Bytes(Rc::from(&b"bc"[..])),
                ),
                (
                    "bytes.slice",
                    vec![Value::I64(n), Value::I64(3), bytes.clone()],
                    Value::Bytes(Rc::from(&b""[..])),
                ),
                (
                    "array.slice",
                    vec![Value::I64(1), Value::I64(n), array.clone()],
                    Value::Array(Rc::new(vec![Value::I64(2), Value::I64(3)])),
                ),
                (
                    "array.slice",
                    vec![Value::I64(n), Value::I64(3), array.clone()],
                    Value::Array(Rc::new(vec![])),
                ),
                (
                    "string.repeat",
                    vec![Value::I64(n), Value::str("")],
                    Value::str(""),
                ),
                (
                    "pad-left",
                    vec![Value::I64(n), Value::str(""), Value::str("keep")],
                    Value::str("keep"),
                ),
                (
                    "trits.unpack",
                    vec![Value::I64(n), Value::Bytes(Rc::from(&b"\0"[..]))],
                    Value::list(vec![Value::Trit(-1); 5]),
                ),
            ] {
                let actual = interpreter
                    .prim_std(symbol, &mut arguments, &[], &MT::unit())
                    .unwrap()
                    .unwrap();
                assert_eq!(actual, expected, "{symbol} {n}");
            }
        }
        let vector = MT::Con(
            "std::Vec".into(),
            vec![MT::Nat(1u64 << 32), MT::con("std::I64")],
        );
        let result = MT::Con("std::Option".into(), vec![vector.clone()]);
        let actual = interpreter
            .prim_std(
                "simd.from-array",
                &mut [Value::Array(Rc::new(vec![]))],
                &[],
                &result,
            )
            .unwrap()
            .unwrap();
        assert_eq!(actual, none());
        // F128 lanes occupy sixteen bytes even when narrow-array packing is off.
        let oversized = MT::Con(
            "std::Vec".into(),
            vec![
                MT::Nat(((usize::MAX - 8) / 16 + 1) as u64),
                MT::con("std::F128"),
            ],
        );
        let actual = interpreter
            .prim_std(
                "simd.splat",
                &mut [Value::F128(Binary128::from_f64(0.0))],
                &[],
                &oversized,
            )
            .unwrap();
        assert!(matches!(actual, Err(Ctl::Trap(message)) if message == "array too large"));
        if usize::BITS == 32 {
            let actual = interpreter
                .prim_std("simd.splat", &mut [Value::I64(0)], &[], &vector)
                .unwrap();
            assert!(matches!(actual, Err(Ctl::Trap(message)) if message == "array too large"));
        }
    }
}
