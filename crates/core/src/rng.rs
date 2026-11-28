//! Chance from a seed. Part of the realtime kit (`kits/realtime/README.md`).
//!
//! The core never reads a random device (BUILDER-SPEC.md, D2). The page
//! draws a seed once, from `crypto.getRandomValues`, and passes it in; the
//! core keeps it, so a replay, a test or the other browser in a lockstep
//! match can run the same sequence again. (Peter's games pass entropy in
//! the same way.)
//!
//! ```text
//! // web/app.js
//! const seed = new Uint32Array(1);
//! crypto.getRandomValues(seed);
//! const game = new Game(strings, seed[0]);
//! ```
//!
//! The generator is SplitMix64: one 64-bit state, a fixed step, and a mix.
//! It is fast and well spread for games. It is not for secrets.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// A whole number from 0 up to, not including, `n`. `n` must be above 0.
    /// Uses the high half of a 64-bit product, so there is no modulo; the
    /// bias is below one part in four billion.
    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next_u32() as u64 * n as u64) >> 32) as u32
    }

    /// From `lo` to `hi`, both included.
    pub fn between(&mut self, lo: i32, hi: i32) -> i32 {
        let span = (hi as i64 - lo as i64 + 1) as u32;
        lo + self.below(span) as i32
    }

    /// True `num` times in `den`.
    pub fn chance(&mut self, num: u32, den: u32) -> bool {
        self.below(den) < num
    }

    /// Cube Circles: a generator for one draw, keyed by what it is for, so
    /// two runs on one seed draw the same numbers wherever their rules agree
    /// (DESIGN.md, Shape). The key is mixed through one SplitMix64 step
    /// before use, so neighbouring keys give unrelated sequences.
    pub fn keyed(seed: u64, week: u32, entity: u32, purpose: u32) -> Rng {
        let key = seed
            ^ (week as u64 + 1).wrapping_mul(0xd1b5_4a32_d192_ed03)
            ^ (entity as u64 + 1).wrapping_mul(0xaef1_7502_108e_f2d9)
            ^ (purpose as u64 + 1).wrapping_mul(0x8cb9_2ba7_2f3d_8dd7);
        let mut mixer = Rng::new(key);
        Rng::new(mixer.next_u64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_values_match_the_published_splitmix64_sequence() {
        // SplitMix64 from seed 0, worked out separately from the published
        // algorithm (a five-line transcription in another language)
        let mut r = Rng::new(0);
        assert_eq!(r.next_u64(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(r.next_u64(), 0x6e78_9e6a_a1b9_65f4);
    }

    #[test]
    fn the_same_seed_gives_the_same_sequence_and_another_does_not() {
        let a: Vec<u32> = {
            let mut r = Rng::new(42);
            (0..8).map(|_| r.next_u32()).collect()
        };
        let b: Vec<u32> = {
            let mut r = Rng::new(42);
            (0..8).map(|_| r.next_u32()).collect()
        };
        let c: Vec<u32> = {
            // differs from 42 only in a high bit
            let mut r = Rng::new(42 + (1 << 40));
            (0..8).map(|_| r.next_u32()).collect()
        };
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn below_and_between_stay_in_range_and_reach_every_value() {
        let mut r = Rng::new(7);
        let mut seen = [0u32; 6];
        for _ in 0..600 {
            let v = r.between(-2, 3);
            assert!((-2..=3).contains(&v), "{v}");
            seen[(v + 2) as usize] += 1;
        }
        assert!(seen.iter().all(|&n| n > 50), "{seen:?}");
        assert!((0..100).all(|_| r.below(1) == 0));
        // seed 0's first u32 is 0xe220a839 = 3793791033; scaled to ten
        // values that is 3793791033 * 10 / 2^32 = 8.83, so 8 (a modulo
        // would give 3)
        assert_eq!(Rng::new(0).below(10), 8);
    }

    #[test]
    fn keyed_generators_repeat_for_one_key_and_differ_for_another() {
        let a = Rng::keyed(5, 3, 7, 1).next_u64();
        assert_eq!(a, Rng::keyed(5, 3, 7, 1).next_u64());
        assert_ne!(a, Rng::keyed(5, 3, 7, 2).next_u64());
        assert_ne!(a, Rng::keyed(5, 3, 8, 1).next_u64());
        assert_ne!(a, Rng::keyed(5, 4, 7, 1).next_u64());
        assert_ne!(a, Rng::keyed(6, 3, 7, 1).next_u64());
    }

    #[test]
    fn chance_is_never_and_always_at_its_ends() {
        let mut r = Rng::new(9);
        assert!((0..100).all(|_| !r.chance(0, 3)));
        assert!((0..100).all(|_| r.chance(3, 3)));
    }
}
