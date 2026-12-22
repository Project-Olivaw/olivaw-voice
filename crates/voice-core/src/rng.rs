//! A small deterministic random source: the same seed gives the same phrase on the Mac and on the
//! robot, and the next seed gives a different one.

/// Mixes 32 bits ("lowbias32" by Chris Wellons): consecutive inputs give unrelated outputs.
pub const fn hash32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

/// PCG-style generator: 64-bit state, 32-bit output.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// A generator for `seed`. Every seed, 0 included, is fine.
    pub const fn new(seed: u32) -> Self {
        let s = (hash32(seed) as u64) << 32 | hash32(seed ^ 0x9e37_79b9) as u64;
        Self { state: s | 1 }
    }

    /// Next 32 random bits.
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// Uniform integer in `lo..=hi` (returns `lo` when `hi < lo`).
    pub fn range(&mut self, lo: u32, hi: u32) -> u32 {
        if hi <= lo {
            return lo;
        }
        let span = u64::from(hi - lo) + 1;
        lo + ((u64::from(self.next_u32()) * span) >> 32) as u32
    }

    /// Uniform integer in `lo..=hi` as `u16`.
    pub fn range16(&mut self, lo: u16, hi: u16) -> u16 {
        self.range(u32::from(lo), u32::from(hi)) as u16
    }

    /// Uniform float in 0..1.
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }

    /// True with probability `pct` percent.
    pub fn chance(&mut self, pct: u32) -> bool {
        self.range(0, 99) < pct
    }

    /// One element of a non-empty slice (the first when empty slices are passed by mistake).
    pub fn pick<T: Copy>(&mut self, items: &[T], fallback: T) -> T {
        if items.is_empty() {
            return fallback;
        }
        items[self.range(0, items.len() as u32 - 1) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_numbers_other_seed_other_numbers() {
        let a: [u32; 4] = core::array::from_fn({
            let mut r = Rng::new(7);
            move |_| r.next_u32()
        });
        let b: [u32; 4] = core::array::from_fn({
            let mut r = Rng::new(7);
            move |_| r.next_u32()
        });
        let c: [u32; 4] = core::array::from_fn({
            let mut r = Rng::new(8);
            move |_| r.next_u32()
        });
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn range_stays_inside_and_covers_the_ends() {
        let mut r = Rng::new(1);
        let (mut lo, mut hi) = (false, false);
        for _ in 0..2000 {
            let v = r.range(3, 6);
            assert!((3..=6).contains(&v));
            lo |= v == 3;
            hi |= v == 6;
        }
        assert!(lo && hi);
    }
}
