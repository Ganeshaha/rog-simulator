//! Small pieces shared by both engines and the front ends: the random number generator, and the JavaScript
//! behaviours the original simulator relied on (number formatting and V8's sort for an inconsistent comparator), so
//! that the Rust port plays exactly the same games and prints exactly the same reports.

/// mulberry32, bit for bit the generator of the JavaScript version.
#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self { Rng(seed) }
    /// From a JS number: `a |= 0` keeps the low 32 bits.
    pub fn from_f64(x: f64) -> Self { Rng(js_to_u32(x)) }
    #[inline]
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
    /// A second stream that does not move this one: for draws made beside the game (research/17_audit_fixes), so the
    /// game's own shuffles stay as they were.
    pub fn fork(&self, salt: u32) -> Rng {
        let mut r = Rng(self.0 ^ salt.wrapping_mul(0x9E37_79B9));
        r.next();
        r
    }
    /// Math.floor(rng() * n)
    #[inline]
    pub fn below(&mut self, n: usize) -> usize { (self.next() * n as f64).floor() as usize }
}

/// ToInt32 / ToUint32 of a finite JS number (the low 32 bits of its integer part).
pub fn js_to_u32(x: f64) -> u32 {
    if !x.is_finite() { return 0; }
    let t = x.trunc();
    let m = t.rem_euclid(4294967296.0);
    m as u32
}

/// Number.prototype.toFixed(digits) for the values the reports print (|x| < 1e21).
pub fn to_fixed(x: f64, digits: usize) -> String {
    if x.is_nan() { return "NaN".into(); }
    let neg = x < 0.0;
    // Exact decimal expansion of the double, far past any digit that matters, then round half up as JS does.
    let s = format!("{:.*}", digits + 40, x.abs());
    let (int_part, frac_part) = s.split_once('.').unwrap();
    let mut digs: Vec<u8> = int_part.bytes().chain(frac_part.bytes().take(digits)).map(|b| b - b'0').collect();
    let rest = &frac_part.as_bytes()[digits..];
    let round_up = rest[0] >= b'5';
    if round_up {
        let mut i = digs.len();
        loop {
            if i == 0 { digs.insert(0, 1); break; }
            i -= 1;
            if digs[i] == 9 { digs[i] = 0; } else { digs[i] += 1; break; }
        }
    }
    let int_len = digs.len() - digits;
    let mut out = String::new();
    if neg { out.push('-'); } // JS keeps the sign: (-0.04).toFixed(1) is "-0.0" 
    for d in &digs[..int_len] { out.push((b'0' + d) as char); }
    if digits > 0 {
        out.push('.');
        for d in &digs[int_len..] { out.push((b'0' + d) as char); }
    }
    out
}

/// (12345).toLocaleString() in an en-US locale: thousands separated by commas.
pub fn locale_int(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// String.prototype.padStart with spaces.
pub fn pad_start(s: &str, n: usize) -> String {
    let len = s.chars().count();
    if len >= n { s.to_string() } else { format!("{}{}", " ".repeat(n - len), s) }
}
pub fn pad_end(s: &str, n: usize) -> String {
    let len = s.chars().count();
    if len >= n { s.to_string() } else { format!("{}{}", s, " ".repeat(n - len)) }
}

/// Array.prototype.sort as V8 runs it on short arrays (TimSort: one natural run, then binary insertion).
/// Only needed where the comparator is not a consistent ordering; any stable sort gives the same answer otherwise.
pub fn v8_sort<T: Copy>(v: &mut [T], mut cmp: impl FnMut(T, T) -> f64) {
    let n = v.len();
    if n < 2 { return; }
    // For n < 64 the whole array is one run of minimum length n.
    assert!(n < 64, "v8_sort is only written for short arrays");
    // CountAndMakeRun(0, n)
    let mut run = 2;
    let descending = cmp(v[1], v[0]) < 0.0;
    let mut prev = v[1];
    for &cur in v.iter().skip(2) {
        let order = cmp(cur, prev);
        if descending { if order >= 0.0 { break; } } else if order < 0.0 { break; }
        prev = cur;
        run += 1;
    }
    if descending { v[..run].reverse(); }
    // BinaryInsertionSort(0, run, n)
    let mut start = run;
    while start < n {
        let pivot = v[start];
        let (mut left, mut right) = (0usize, start);
        while left < right {
            let mid = left + ((right - left) >> 1);
            if cmp(pivot, v[mid]) < 0.0 { right = mid; } else { left = mid + 1; }
        }
        let mut p = start;
        while p > left { v[p] = v[p - 1]; p -= 1; }
        v[left] = pivot;
        start += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mulberry_matches_js() {
        // node -e "const S=require('./engine/sim.js');const r=S.mulberry32(777);console.log([r(),r(),r()])"
        let mut r = Rng::new(777);
        let v: Vec<f64> = (0..3).map(|_| r.next()).collect();
        assert_eq!(v, vec![0.6863787178881466, 0.03445141832344234, 0.19238732964731753]);
    }
    #[test]
    fn to_fixed_rounds_half_up() {
        assert_eq!(to_fixed(0.25, 1), "0.3");
        assert_eq!(to_fixed(1.005, 2), "1.00"); // 1.005 is below the tie as a double
        assert_eq!(to_fixed(12.0, 1), "12.0");
        assert_eq!(to_fixed(99.96, 1), "100.0");
        assert_eq!(to_fixed(-0.04, 1), "-0.0");
        assert_eq!(to_fixed(-0.0, 1), "0.0");
        assert_eq!(locale_int(10005), "10,005");
    }
}
