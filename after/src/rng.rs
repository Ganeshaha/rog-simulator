//! Small seeded generator (splitmix64 seeding, xoshiro256**), one stream per (seed, position, sample) so results do
//! not depend on the number of threads.
pub struct Rng { s: [u64; 4] }
fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
impl Rng {
    pub fn new(seed: u64, a: u64, b: u64) -> Rng {
        let mut x = seed ^ a.wrapping_mul(0xD1B54A32D192ED03) ^ b.wrapping_mul(0x8CB92BA72F3D8DD7).rotate_left(17);
        let mut s = [0u64; 4];
        for v in s.iter_mut() { *v = splitmix(&mut x); }
        Rng { s }
    }
    pub fn next_u64(&mut self) -> u64 {
        let r = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0]; self.s[3] ^= self.s[1]; self.s[1] ^= self.s[2]; self.s[0] ^= self.s[3];
        self.s[2] ^= t; self.s[3] = self.s[3].rotate_left(45);
        r
    }
    /// uniform in 0..n (multiply-shift; bias below 2^-60 for the sizes used here)
    pub fn below(&mut self, n: usize) -> usize { (((self.next_u64() as u128) * (n as u128)) >> 64) as usize }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() { let j = self.below(i + 1); v.swap(i, j); }
    }
}
