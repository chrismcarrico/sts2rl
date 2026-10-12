//! Port of `MegaCrit.Sts2.Core.Random.{MegaRandom, Rng}`.
//!
//! Every public draw consumes exactly one xoshiro256** step and bumps `counter`,
//! matching the C# `Rng.Counter` so saves can fast-forward.

use serde::{Deserialize, Serialize};

use super::hash::deterministic_hash_code;
use super::round::round_half_even;

#[inline]
fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(11400714819323198485);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(13787848793156543929);
    z = (z ^ (z >> 27)).wrapping_mul(10723151780598845931);
    z ^ (z >> 31)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rng {
    s: [u64; 4],
    seed: u32,
    counter: i32,
}

impl Rng {
    /// `new Rng(uint seed, int counter = 0)`
    pub fn new(seed: u32) -> Self {
        let mut x = seed as u64;
        let s = [
            splitmix64(&mut x),
            splitmix64(&mut x),
            splitmix64(&mut x),
            splitmix64(&mut x),
        ];
        Rng { s, seed, counter: 0 }
    }

    /// `new Rng(uint seed, string name)`
    pub fn named(seed: u32, name: &str) -> Self {
        Rng::new(seed.wrapping_add(deterministic_hash_code(name) as u32))
    }

    pub fn with_counter(seed: u32, counter: i32) -> Self {
        let mut r = Rng::new(seed);
        r.fast_forward(counter);
        r
    }

    pub fn seed(&self) -> u32 {
        self.seed
    }

    pub fn counter(&self) -> i32 {
        self.counter
    }

    pub fn fast_forward(&mut self, target: i32) {
        assert!(self.counter <= target, "cannot fast-forward an Rng to a lower counter");
        while self.counter < target {
            self.counter += 1;
            self.next_u64();
        }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let [mut s0, mut s1, mut s2, mut s3] = self.s;
        let result = s1.wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s1 << 17;
        s2 ^= s0;
        s3 ^= s1;
        s1 ^= s2;
        s0 ^= s3;
        s2 ^= t;
        s3 = s3.rotate_left(45);
        self.s = [s0, s1, s2, s3];
        result
    }

    #[inline]
    fn raw_double(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * 1.1102230246251565E-16
    }

    /// `MegaRandom.Next(int maxValue)`
    #[inline]
    fn raw_next(&mut self, max: i32) -> i32 {
        assert!(max >= 1, "maxValue must be > 0");
        (self.raw_double() * max as f64) as i32
    }

    /// `MegaRandom.Next(int minValue, int maxValue)`
    #[inline]
    fn raw_next_range(&mut self, min: i32, max: i32) -> i32 {
        assert!(min < max, "maxValue must be > minValue");
        let range = max as i64 - min as i64;
        if range <= i32::MAX as i64 {
            ((self.raw_double() * (range as i32) as f64) as i32).wrapping_add(min)
        } else {
            ((self.raw_double() * range as f64) as i64 + min as i64) as i32
        }
    }

    pub fn next_bool(&mut self) -> bool {
        self.counter += 1;
        self.raw_next(2) == 0
    }

    /// `NextInt(int maxExclusive = int.MaxValue)`
    pub fn next_int(&mut self, max_exclusive: i32) -> i32 {
        self.counter += 1;
        self.raw_next(max_exclusive)
    }

    pub fn next_int_range(&mut self, min_inclusive: i32, max_exclusive: i32) -> i32 {
        assert!(min_inclusive < max_exclusive, "Minimum must be lower than maximum.");
        self.counter += 1;
        self.raw_next_range(min_inclusive, max_exclusive)
    }

    pub fn next_unsigned_int_range(&mut self, min_inclusive: u32, max_exclusive: u32) -> u32 {
        assert!(min_inclusive < max_exclusive);
        self.counter += 1;
        let d = self.raw_double();
        let range = (max_exclusive - min_inclusive) as f64;
        min_inclusive.wrapping_add((d * range) as u32)
    }

    /// `NextFloat(float max = 1f)`
    pub fn next_float(&mut self, max: f32) -> f32 {
        self.next_float_range(0.0, max)
    }

    pub fn next_float_range(&mut self, min: f32, max: f32) -> f32 {
        assert!(min <= max, "Minimum must not be higher than maximum.");
        self.counter += 1;
        (self.raw_double() * (max - min) as f64 + min as f64) as f32
    }

    pub fn next_double(&mut self) -> f64 {
        self.counter += 1;
        self.raw_double()
    }

    pub fn next_double_range(&mut self, min: f64, max: f64) -> f64 {
        assert!(min <= max);
        self.counter += 1;
        self.raw_double() * (max - min) + min
    }

    pub fn next_gaussian_int(&mut self, mean: i32, std_dev: i32, min: i32, max: i32) -> i32 {
        loop {
            let d = 1.0 - self.next_double();
            let n = 1.0 - self.next_double();
            let z = libm::sqrt(-2.0 * libm::log(d)) * libm::sin(std::f64::consts::PI * 2.0 * n);
            let a = mean as f64 + std_dev as f64 * z;
            let r = round_half_even(a) as i32;
            if r >= min && r <= max {
                return r;
            }
        }
    }

    /// `NextItem`: index into a collection of `len` items; `None` (and no draw) when empty.
    pub fn next_index(&mut self, len: usize) -> Option<usize> {
        if len == 0 {
            return None;
        }
        Some(self.next_int_range(0, len as i32) as usize)
    }

    pub fn next_item<T: Copy>(&mut self, items: &[T]) -> Option<T> {
        self.next_index(items.len()).map(|i| items[i])
    }

    /// `WeightedNextItem(items, weightFetcher)`: returns the chosen index, `None` if the scan falls through.
    pub fn weighted_next_index(&mut self, weights: &[f32]) -> Option<usize> {
        let r = self.next_float(1.0);
        weighted_index(r, weights)
    }

    /// `IEnumerableExtensions.TakeRandom(count, rng)`: `ToList().UnstableShuffle(rng).Take(count)`.
    /// The whole list is shuffled, whatever `count` is.
    pub fn take_random<T>(&mut self, mut list: Vec<T>, count: i32) -> Vec<T> {
        self.shuffle(&mut list);
        list.truncate(count.max(0) as usize);
        list
    }

    /// `Rng.Shuffle(IList)` and `ListExtensions.UnstableShuffle` (identical Fisher-Yates).
    pub fn shuffle<T>(&mut self, list: &mut [T]) {
        let mut n = list.len();
        while n > 1 {
            n -= 1;
            let j = self.next_int(n as i32 + 1) as usize;
            list.swap(n, j);
        }
    }
}

/// Static `Rng.WeightedNextItem(float randInput, ...)`. `Enumerable.Sum(Func<T,float>)`
/// accumulates in f64 and casts to f32.
pub fn weighted_index(rand_input: f32, weights: &[f32]) -> Option<usize> {
    let sum = super::linq::sum_f32(weights.iter().copied());
    let mut n = rand_input * sum;
    for (i, w) in weights.iter().enumerate() {
        n -= *w;
        if n <= 0.0 {
            return Some(i);
        }
    }
    None
}
