use std::{cmp, cmp::min, fs::File, io::BufWriter, ops};

use aoclib_rs::gcd;

use num_traits::{One, Zero};

#[macro_export]
macro_rules! printwriteln {
    ($writer:expr, $fmt:literal) => {
        {
            println!($fmt);
            writeln!($writer, $fmt)
        }
    };
    ($writer:expr, $fmt:literal, $($args:expr),+) => {
        {
            println!($fmt, $($args),+);
            writeln!($writer, $fmt, $($args),+)
        }
    };
}

pub fn prep_output(problem: u16) -> anyhow::Result<BufWriter<File>> {
    const OUTPUTS_DIR: &str = "outputs";

    let write_file = File::create(format!("{}/{:04}.txt", OUTPUTS_DIR, problem))?;
    let writer = BufWriter::new(write_file);

    Ok(writer)
}

/// Computes the value of the ith fibonacci number, where we we define `fib(0) = 1` and
/// `fib(1) = 1`. Use this function if you just want a single fibonacci number, or `Fibber` if
/// you'll be querying for many fibonacci numbers.
///
/// ```
/// use euler::fib;
///
/// assert_eq!(fib(0), 1);
/// assert_eq!(fib(1), 1);
/// assert_eq!(fib(2), 2);
/// assert_eq!(fib(3), 3);
/// assert_eq!(fib(4), 5);
/// assert_eq!(fib(5), 8);
/// assert_eq!(fib(6), 13);
/// assert_eq!(fib(19), 6765);
/// ```
pub fn fib(i: usize) -> i64 {
    if i == 0 || i == 1 {
        return 1;
    }

    let mut curr = None;
    let mut prev = 1;
    let mut prev_prev = 1;
    for _ in 2..=i {
        curr = Some(prev + prev_prev);
        prev_prev = prev;
        prev = curr.unwrap();
    }

    curr.unwrap()
}

/// Computes the value of the ith fibonacci number, where we we define `fib(0) = 1` and
/// `fib(1) = 1`. Use this struct if you'll be querying for many fibonacci numbers, or `fib()` if
/// you just want a single fibonacci number. The capacity must be of size at least `i + 1`.
pub struct Fibber {
    buf: Vec<Option<i64>>,
}

impl Fibber {
    /// Creates a new `Fibber` with an initial capacity of `cap`.
    pub fn new(cap: usize) -> Self {
        Self {
            buf: vec![None; cap],
        }
    }

    /// Returns the current capacity.
    pub fn cap(&self) -> usize {
        self.buf.len()
    }

    /// Expands the capacity by `i`.
    pub fn expand_by(&mut self, i: usize) {
        for _ in 0..i {
            self.buf.push(None);
        }
    }

    /// Expands the capacity to `i` total. `i` must be at least the current capacity.
    pub fn expand_to(&mut self, i: usize) {
        for _ in 0..(i - self.buf.len()) {
            self.buf.push(None);
        }
    }

    /// Computes the value of the ith fibonacci number, where we we define `fib(0) = 1` and
    /// `fib(1) = 1`. Use this function if you'll be querying for many fibonacci numbers, or
    /// `fib()` if you just want a single fibonacci number. The capacity must be of size at least
    /// `i + 1`.
    ///
    /// ```
    /// use euler::Fibber;
    ///
    /// let mut f = Fibber::new(7);
    ///
    /// assert_eq!(f.cap(), 7);
    ///
    /// assert_eq!(f.fib(0), 1);
    /// assert_eq!(f.fib(1), 1);
    /// assert_eq!(f.fib(2), 2);
    /// assert_eq!(f.fib(3), 3);
    /// assert_eq!(f.fib(4), 5);
    /// assert_eq!(f.fib(5), 8);
    /// assert_eq!(f.fib(6), 13);
    ///
    /// f.expand_to(18);
    /// assert_eq!(f.cap(), 18);
    /// f.expand_by(2);
    /// assert_eq!(f.cap(), 20);
    ///
    /// assert_eq!(f.fib(19), 6765);
    /// ```
    pub fn fib(&mut self, i: usize) -> i64 {
        if i == 0 || i == 1 {
            return 1;
        }
        self.buf[0] = Some(1);
        self.buf[1] = Some(1);

        let mut stack = vec![i];
        while !stack.is_empty() {
            let curr_index = *stack.last().unwrap();
            if self.buf[curr_index].is_some() {
                stack.pop();
                continue;
            }

            let Some(prev_val) = self.buf[curr_index - 1] else {
                stack.push(curr_index - 1);
                continue;
            };
            let Some(prev_prev_val) = self.buf[curr_index - 2] else {
                stack.push(curr_index - 2);
                continue;
            };

            stack.pop();
            self.buf[curr_index] = Some(prev_val + prev_prev_val);
        }

        self.buf[i].unwrap()
    }
}

/// Determines whether a string is a [palindrome](https://en.wikipedia.org/wiki/Palindrome).
///
/// ```
/// use euler::is_palindrome_bytes;
///
/// assert!(is_palindrome_bytes(""));
/// assert!(is_palindrome_bytes("1"));
/// assert!(is_palindrome_bytes("11"));
/// assert!(is_palindrome_bytes("101"));
/// assert!(is_palindrome_bytes("1001"));
/// assert!(is_palindrome_bytes("10201"));
/// assert!(!is_palindrome_bytes("12"));
/// assert!(!is_palindrome_bytes("102"));
/// assert!(!is_palindrome_bytes("1021"));
/// assert!(!is_palindrome_bytes("10221"));
/// ```
pub fn is_palindrome_bytes(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }

    let b = s.as_bytes();
    let middle = b.len() / 2;
    for i in 0..middle {
        if b[i] != b[b.len() - 1 - i] {
            return false;
        }
    }
    true
}

/// Description below is copied directly from the pseudocode algorithm at
/// <https://en.wikipedia.org/wiki/Sieve_of_Atkin> in accordance with the CC BY-SA 4.0 license at
/// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
///
/// > // set of wheel "hit" positions for a 2/3/5 wheel rolled twice as per the Atkin algorithm
/// > s ← {1,7,11,13,17,19,23,29,31,37,41,43,47,49,53,59}
const SIEVE_OF_ATKIN_S: [usize; 16] =
    [1, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 49, 53, 59];

// Most comments in this function are copied directly from the pseudocode algorithm at
// <https://en.wikipedia.org/wiki/Sieve_of_Atkin> in accordance with the CC BY-SA 4.0 license at
// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
//
/// Returns a `Vec<bool>` of `is_prime` up to (and including) `limit`. `is_prime[n]` indicates
/// whether or not `n` is prime. Implemented using the
/// [Sieve of Atkin](https://en.wikipedia.org/wiki/Sieve_of_Atkin).
///
/// ```
/// use euler::is_prime_up_to;
///
/// assert_eq!(
///     is_prime_up_to(20),
///     vec![
///         false, /* 0 */
///         false, /* 1 */
///         true,  /* 2 */
///         true,  /* 3 */
///         false, /* 4 */
///         true,  /* 5 */
///         false, /* 6 */
///         true,  /* 7 */
///         false, /* 8 */
///         false, /* 9 */
///         false, /* 10 */
///         true,  /* 11 */
///         false, /* 12 */
///         true,  /* 13 */
///         false, /* 14 */
///         false, /* 15 */
///         false, /* 16 */
///         true,  /* 17 */
///         false, /* 18 */
///         true,  /* 19 */
///         false  /* 20 */
///     ]
/// );
/// ```
pub fn is_prime_up_to(limit: usize) -> Vec<bool> {
    let mut is_prime = vec![false; limit + 61];

    // // Initialize the sieve with enough wheels to include limit:
    // for n ← 60 × w + x where w ∈ {0,1,...,limit ÷ 60}, x ∈ s:
    //     is_prime(n) ← false
    for w in 0..=(limit / 60) {
        for x in SIEVE_OF_ATKIN_S.iter() {
            is_prime[60 * w + x] = false;
        }
    }

    // // Put in candidate primes:
    // //   integers which have an odd number of
    // //   representations by certain quadratic forms.
    // // Algorithm step 3.1:
    // for n ≤ limit, n ← 4x²+y² where x ∈ {1,2,...} and y ∈ {1,3,...} // all x's and only odd y's
    //     if n mod 60 ∈ {1,13,17,29,37,41,49,53}:
    //         is_prime(n) ← ¬is_prime(n)   // toggle state
    sieve_of_atkin_step_3(
        limit,
        &mut is_prime,
        1..,                  /* x_range */
        |_| (1..).step_by(2), /* y_range */
        |_| 1,                /* y_lim */
        |x, y| 4 * x * x + y * y,
        |is_prime: &mut Vec<bool>, n| match n % 60 {
            1 | 13 | 17 | 29 | 37 | 41 | 49 | 53 => is_prime[n] = !is_prime[n],
            _ => {}
        },
    );

    // // Algorithm step 3.2:
    // for n ≤ limit, n ← 3x²+y² where x ∈ {1,3,...} and y ∈ {2,4,...} // only odd x's
    //     if n mod 60 ∈ {7,19,31,43}:                                 // and even y's
    //         is_prime(n) ← ¬is_prime(n)   // toggle state
    sieve_of_atkin_step_3(
        limit,
        &mut is_prime,
        (1..).step_by(2),     /* x_range */
        |_| (2..).step_by(2), /* y_range */
        |_| 2,                /* y_lim */
        |x, y| 3 * x * x + y * y,
        |is_prime: &mut Vec<bool>, n| match n % 60 {
            7 | 19 | 31 | 43 => is_prime[n] = !is_prime[n],
            _ => {}
        },
    );

    // // Algorithm step 3.3:
    // for n ≤ limit, n ← 3x²-y² where x ∈ {2,3,...} and y ∈ {x-1,x-3,...,1} //all even/odd
    //     if n mod 60 ∈ {11,23,47,59}:                                   // odd/even combos
    //         is_prime(n) ← ¬is_prime(n)   // toggle state
    sieve_of_atkin_step_3(
        limit,
        &mut is_prime,
        2..,                                /* x_range */
        |x| (1..=(x - 1)).rev().step_by(2), /* y_range */
        |x| x - 1,                          /* y_lim */
        |x, y| 3 * x * x - y * y,
        |is_prime: &mut Vec<bool>, n| match n % 60 {
            11 | 23 | 47 | 59 => is_prime[n] = !is_prime[n],
            _ => {}
        },
    );

    // // Eliminate composites by sieving, only for those occurrences on the wheel:
    // for n² ≤ limit, n ← 60 × w + x where w ∈ {0,1,...}, x ∈ s, n ≥ 7:
    //     if is_prime(n):
    //         // n is prime, omit multiples of its square; this is sufficient
    //         // because square-free composites can't get on this list
    //         for c ≤ limit, c ← n² × (60 × w + x) where w ∈ {0,1,...}, x ∈ s:
    //             is_prime(c) ← false
    'outer_outer: for w in 0.. {
        for x in SIEVE_OF_ATKIN_S.iter() {
            let n = 60 * w + x;
            if n < 7 {
                continue;
            }

            if n * n > limit {
                if *x == 1 {
                    break 'outer_outer;
                }
                continue 'outer_outer;
            }

            if !is_prime[n] {
                continue;
            }

            'inner_outer: for w in 0.. {
                for x in SIEVE_OF_ATKIN_S.iter() {
                    let c = n * n * (60 * w + x);
                    if c > limit {
                        if *x == 1 {
                            break 'inner_outer;
                        }
                        continue 'inner_outer;
                    }

                    is_prime[c] = false;
                }
            }
        }
    }

    // // one sweep to produce a sequential list of primes up to limit:
    // output 2, 3, 5
    // for 7 ≤ n ≤ limit, n ← 60 × w + x where w ∈ {0,1,...}, x ∈ s:
    //     if is_prime(n): output n
    is_prime[2] = true;
    is_prime[3] = true;
    is_prime[5] = true;
    // The rest is done in `primes_up_to()`.

    is_prime.truncate(limit + 1);
    is_prime
}

/// This can be reused for all 3 parts of Step 3 of the Sieve of Atkin. For example, below is a
/// description of Step 3.1, copied directly from the pseudocode algorithm at
/// <https://en.wikipedia.org/wiki/Sieve_of_Atkin> in accordance with the CC BY-SA 4.0 license at
/// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
///
/// // Put in candidate primes:
/// //   integers which have an odd number of
/// //   representations by certain quadratic forms.
/// // Algorithm step 3.1:
/// for n ≤ limit, n ← 4x²+y² where x ∈ {1,2,...} and y ∈ {1,3,...} // all x's and only odd y's
///     if n mod 60 ∈ {1,13,17,29,37,41,49,53}:
///         is_prime(n) ← ¬is_prime(n)   // toggle state
fn sieve_of_atkin_step_3<YR, YL, I, N, M>(
    limit: usize,
    is_prime: &mut Vec<bool>,
    x_range: impl Iterator<Item = usize>,
    mut y_range: YR,
    mut y_lim: YL,
    mut n_fn: N,
    mut match_fn: M,
) where
    YR: FnMut(usize) -> I,
    I: Iterator<Item = usize>,
    YL: FnMut(usize) -> usize,
    N: FnMut(usize, usize) -> usize,
    M: FnMut(&mut Vec<bool>, usize),
{
    'outer: for x in x_range {
        for y in y_range(x) {
            let n = n_fn(x, y);
            if n > limit {
                if y == y_lim(x) {
                    break 'outer;
                }
                continue 'outer;
            }

            match_fn(is_prime, n);
        }
    }
}

/// Converts an `is_prime: Vec<bool>` into a list of primes. See test on `primes_up_to()`.
pub fn is_prime_up_to_to_primes_up_to(is_prime: &[bool]) -> Vec<usize> {
    // Comment below is copied directly from the pseudocode algorithm at
    // <https://en.wikipedia.org/wiki/Sieve_of_Atkin> in accordance with the CC BY-SA 4.0 license at
    // <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
    //
    // // one sweep to produce a sequential list of primes up to limit:
    // output 2, 3, 5
    // for 7 ≤ n ≤ limit, n ← 60 × w + x where w ∈ {0,1,...}, x ∈ s:
    //     if is_prime(n): output n
    let mut v = vec![2, 3, 5];

    'outer: for w in 0.. {
        for x in SIEVE_OF_ATKIN_S.iter() {
            let n = 60 * w + x;
            if n < 7 {
                continue;
            }
            if n >= is_prime.len() {
                if *x == 1 {
                    break 'outer;
                }
                continue 'outer;
            }

            if is_prime[n] {
                v.push(n);
            }
        }
    }

    v.truncate(is_prime.len() - 1);
    v
}

/// Returns a `Vec<usize>` all primes in order up to (and including) `limit`. Implemented using the
/// [Sieve of Atkin](https://en.wikipedia.org/wiki/Sieve_of_Atkin).
///
/// ```
/// use euler::primes_up_to;
///
/// assert_eq!(
///     primes_up_to(7919),
///     vec![
///         2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
///         89, 97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179,
///         181, 191, 193, 197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271,
///         277, 281, 283, 293, 307, 311, 313, 317, 331, 337, 347, 349, 353, 359, 367, 373, 379,
///         383, 389, 397, 401, 409, 419, 421, 431, 433, 439, 443, 449, 457, 461, 463, 467, 479,
///         487, 491, 499, 503, 509, 521, 523, 541, 547, 557, 563, 569, 571, 577, 587, 593, 599,
///         601, 607, 613, 617, 619, 631, 641, 643, 647, 653, 659, 661, 673, 677, 683, 691, 701,
///         709, 719, 727, 733, 739, 743, 751, 757, 761, 769, 773, 787, 797, 809, 811, 821, 823,
///         827, 829, 839, 853, 857, 859, 863, 877, 881, 883, 887, 907, 911, 919, 929, 937, 941,
///         947, 953, 967, 971, 977, 983, 991, 997, 1009, 1013, 1019, 1021, 1031, 1033, 1039, 1049,
///         1051, 1061, 1063, 1069, 1087, 1091, 1093, 1097, 1103, 1109, 1117, 1123, 1129, 1151,
///         1153, 1163, 1171, 1181, 1187, 1193, 1201, 1213, 1217, 1223, 1229, 1231, 1237, 1249,
///         1259, 1277, 1279, 1283, 1289, 1291, 1297, 1301, 1303, 1307, 1319, 1321, 1327, 1361,
///         1367, 1373, 1381, 1399, 1409, 1423, 1427, 1429, 1433, 1439, 1447, 1451, 1453, 1459,
///         1471, 1481, 1483, 1487, 1489, 1493, 1499, 1511, 1523, 1531, 1543, 1549, 1553, 1559,
///         1567, 1571, 1579, 1583, 1597, 1601, 1607, 1609, 1613, 1619, 1621, 1627, 1637, 1657,
///         1663, 1667, 1669, 1693, 1697, 1699, 1709, 1721, 1723, 1733, 1741, 1747, 1753, 1759,
///         1777, 1783, 1787, 1789, 1801, 1811, 1823, 1831, 1847, 1861, 1867, 1871, 1873, 1877,
///         1879, 1889, 1901, 1907, 1913, 1931, 1933, 1949, 1951, 1973, 1979, 1987, 1993, 1997,
///         1999, 2003, 2011, 2017, 2027, 2029, 2039, 2053, 2063, 2069, 2081, 2083, 2087, 2089,
///         2099, 2111, 2113, 2129, 2131, 2137, 2141, 2143, 2153, 2161, 2179, 2203, 2207, 2213,
///         2221, 2237, 2239, 2243, 2251, 2267, 2269, 2273, 2281, 2287, 2293, 2297, 2309, 2311,
///         2333, 2339, 2341, 2347, 2351, 2357, 2371, 2377, 2381, 2383, 2389, 2393, 2399, 2411,
///         2417, 2423, 2437, 2441, 2447, 2459, 2467, 2473, 2477, 2503, 2521, 2531, 2539, 2543,
///         2549, 2551, 2557, 2579, 2591, 2593, 2609, 2617, 2621, 2633, 2647, 2657, 2659, 2663,
///         2671, 2677, 2683, 2687, 2689, 2693, 2699, 2707, 2711, 2713, 2719, 2729, 2731, 2741,
///         2749, 2753, 2767, 2777, 2789, 2791, 2797, 2801, 2803, 2819, 2833, 2837, 2843, 2851,
///         2857, 2861, 2879, 2887, 2897, 2903, 2909, 2917, 2927, 2939, 2953, 2957, 2963, 2969,
///         2971, 2999, 3001, 3011, 3019, 3023, 3037, 3041, 3049, 3061, 3067, 3079, 3083, 3089,
///         3109, 3119, 3121, 3137, 3163, 3167, 3169, 3181, 3187, 3191, 3203, 3209, 3217, 3221,
///         3229, 3251, 3253, 3257, 3259, 3271, 3299, 3301, 3307, 3313, 3319, 3323, 3329, 3331,
///         3343, 3347, 3359, 3361, 3371, 3373, 3389, 3391, 3407, 3413, 3433, 3449, 3457, 3461,
///         3463, 3467, 3469, 3491, 3499, 3511, 3517, 3527, 3529, 3533, 3539, 3541, 3547, 3557,
///         3559, 3571, 3581, 3583, 3593, 3607, 3613, 3617, 3623, 3631, 3637, 3643, 3659, 3671,
///         3673, 3677, 3691, 3697, 3701, 3709, 3719, 3727, 3733, 3739, 3761, 3767, 3769, 3779,
///         3793, 3797, 3803, 3821, 3823, 3833, 3847, 3851, 3853, 3863, 3877, 3881, 3889, 3907,
///         3911, 3917, 3919, 3923, 3929, 3931, 3943, 3947, 3967, 3989, 4001, 4003, 4007, 4013,
///         4019, 4021, 4027, 4049, 4051, 4057, 4073, 4079, 4091, 4093, 4099, 4111, 4127, 4129,
///         4133, 4139, 4153, 4157, 4159, 4177, 4201, 4211, 4217, 4219, 4229, 4231, 4241, 4243,
///         4253, 4259, 4261, 4271, 4273, 4283, 4289, 4297, 4327, 4337, 4339, 4349, 4357, 4363,
///         4373, 4391, 4397, 4409, 4421, 4423, 4441, 4447, 4451, 4457, 4463, 4481, 4483, 4493,
///         4507, 4513, 4517, 4519, 4523, 4547, 4549, 4561, 4567, 4583, 4591, 4597, 4603, 4621,
///         4637, 4639, 4643, 4649, 4651, 4657, 4663, 4673, 4679, 4691, 4703, 4721, 4723, 4729,
///         4733, 4751, 4759, 4783, 4787, 4789, 4793, 4799, 4801, 4813, 4817, 4831, 4861, 4871,
///         4877, 4889, 4903, 4909, 4919, 4931, 4933, 4937, 4943, 4951, 4957, 4967, 4969, 4973,
///         4987, 4993, 4999, 5003, 5009, 5011, 5021, 5023, 5039, 5051, 5059, 5077, 5081, 5087,
///         5099, 5101, 5107, 5113, 5119, 5147, 5153, 5167, 5171, 5179, 5189, 5197, 5209, 5227,
///         5231, 5233, 5237, 5261, 5273, 5279, 5281, 5297, 5303, 5309, 5323, 5333, 5347, 5351,
///         5381, 5387, 5393, 5399, 5407, 5413, 5417, 5419, 5431, 5437, 5441, 5443, 5449, 5471,
///         5477, 5479, 5483, 5501, 5503, 5507, 5519, 5521, 5527, 5531, 5557, 5563, 5569, 5573,
///         5581, 5591, 5623, 5639, 5641, 5647, 5651, 5653, 5657, 5659, 5669, 5683, 5689, 5693,
///         5701, 5711, 5717, 5737, 5741, 5743, 5749, 5779, 5783, 5791, 5801, 5807, 5813, 5821,
///         5827, 5839, 5843, 5849, 5851, 5857, 5861, 5867, 5869, 5879, 5881, 5897, 5903, 5923,
///         5927, 5939, 5953, 5981, 5987, 6007, 6011, 6029, 6037, 6043, 6047, 6053, 6067, 6073,
///         6079, 6089, 6091, 6101, 6113, 6121, 6131, 6133, 6143, 6151, 6163, 6173, 6197, 6199,
///         6203, 6211, 6217, 6221, 6229, 6247, 6257, 6263, 6269, 6271, 6277, 6287, 6299, 6301,
///         6311, 6317, 6323, 6329, 6337, 6343, 6353, 6359, 6361, 6367, 6373, 6379, 6389, 6397,
///         6421, 6427, 6449, 6451, 6469, 6473, 6481, 6491, 6521, 6529, 6547, 6551, 6553, 6563,
///         6569, 6571, 6577, 6581, 6599, 6607, 6619, 6637, 6653, 6659, 6661, 6673, 6679, 6689,
///         6691, 6701, 6703, 6709, 6719, 6733, 6737, 6761, 6763, 6779, 6781, 6791, 6793, 6803,
///         6823, 6827, 6829, 6833, 6841, 6857, 6863, 6869, 6871, 6883, 6899, 6907, 6911, 6917,
///         6947, 6949, 6959, 6961, 6967, 6971, 6977, 6983, 6991, 6997, 7001, 7013, 7019, 7027,
///         7039, 7043, 7057, 7069, 7079, 7103, 7109, 7121, 7127, 7129, 7151, 7159, 7177, 7187,
///         7193, 7207, 7211, 7213, 7219, 7229, 7237, 7243, 7247, 7253, 7283, 7297, 7307, 7309,
///         7321, 7331, 7333, 7349, 7351, 7369, 7393, 7411, 7417, 7433, 7451, 7457, 7459, 7477,
///         7481, 7487, 7489, 7499, 7507, 7517, 7523, 7529, 7537, 7541, 7547, 7549, 7559, 7561,
///         7573, 7577, 7583, 7589, 7591, 7603, 7607, 7621, 7639, 7643, 7649, 7669, 7673, 7681,
///         7687, 7691, 7699, 7703, 7717, 7723, 7727, 7741, 7753, 7757, 7759, 7789, 7793, 7817,
///         7823, 7829, 7841, 7853, 7867, 7873, 7877, 7879, 7883, 7901, 7907, 7919,
///     ]
/// );
/// ```
pub fn primes_up_to(limit: usize) -> Vec<usize> {
    is_prime_up_to_to_primes_up_to(&is_prime_up_to(limit))
}

// Most comments in this function are copied directly from the pseudocode algorithm at
// <https://en.wikipedia.org/wiki/Miller–Rabin_primality_test> in accordance with the CC BY-SA 4.0
// license at
// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
//
/// Determines whether the given integer is prime. Implemented using the
/// [Miller Test](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test#Miller_test).
///
/// ```
/// use euler::{is_prime, is_prime_up_to};
///
/// let primes = is_prime_up_to(7919);
/// for (i, p) in primes.into_iter().enumerate().skip(2) {
///     assert_eq!(is_prime(i as i128), p, "{}", i);
/// }
/// ```
pub fn is_prime(n: i128) -> bool {
    if n <= 1 {
        panic!("can only be called on `n` > 1");
    }

    if n == 2 {
        return true;
    }

    if n % 2 == 0 {
        return false;
    }

    // let s > 0 and d odd > 0 such that n − 1 = (2^s)d  # by factoring out powers of 2 from n − 1
    let (s, d) = miller_test_s_d(n);

    // for all a in the range [2, min(n − 2, ⌊2(ln n)^2⌋)]:
    //     x ← a^d mod n
    //     repeat s times:
    //         y ← x^2 mod n
    //         if y = 1 and x ≠ 1 and x ≠ n − 1 then  # nontrivial square root of 1 modulo n
    //             return “composite”
    //         x ← y
    //     if y ≠ 1 then
    //         return “composite”
    // return “prime”
    let lnn = (n as f64).ln();
    for a in 2..=min(n - 2, (2.0f64 * lnn * lnn).floor() as i128) {
        let mut x = modular_exponentiation(a, d, n);
        let mut y = -1;
        for _ in 0..s {
            y = (x * x) % n;
            if y == 1 && x != 1 && x != n - 1 {
                return false;
            }
            x = y;
        }
        if y == -1 {
            panic!("should be impossible");
        }
        if y != 1 {
            return false;
        }
    }

    true
}

// Comment below is copied directly from the pseudocode algorithm at
// <https://en.wikipedia.org/wiki/Miller–Rabin_primality_test> in accordance with the CC BY-SA 4.0
// license at
// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
//
// let s > 0 and d odd > 0 such that n − 1 = (2^s)d  # by factoring out powers of 2 from n − 1
fn miller_test_s_d(n: i128) -> (i128, i128) {
    if n < 3 || n % 2 == 0 {
        panic!("can only be called with an odd `n >= 3`.");
    }

    let mut s = 0;
    let mut d = n - 1;
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }

    (s, d)
}

// Most comments in this function are copied directly from the Lua code at
// <https://en.wikipedia.org/wiki/Modular_exponentiation#Implementation_in_Lua> in accordance with
// the CC BY-SA 4.0 license at
// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
/// Performs overflow-resistant modular exponentiation:
/// `modular_exponentiation(b, e, m) = b^e % m`.
///
/// This is a direct adaptation of the Lua code at
/// <https://en.wikipedia.org/wiki/Modular_exponentiation#Implementation_in_Lua> in accordance with
/// the CC BY-SA 4.0 license at
/// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
///
/// ```
/// assert_eq!(euler::modular_exponentiation(0, 0, 2), 1);
/// assert_eq!(euler::modular_exponentiation(1, 1, 1), 0);
/// assert_eq!(euler::modular_exponentiation(1, 1, 2), 1);
/// assert_eq!(euler::modular_exponentiation(2, 2, 2), 0);
/// assert_eq!(euler::modular_exponentiation(2, 2, 3), 1);
/// assert_eq!(euler::modular_exponentiation(234, 4532, 574), 394);
/// assert_eq!(euler::modular_exponentiation(234_237_723, 574_234_782, 4_532_834_729_384_234i128), 3_654_188_301_438_557);
/// ```
pub fn modular_exponentiation<T>(mut b: T, mut e: T, m: T) -> T
where
    T: Copy
        + ops::AddAssign<T>
        + ops::Mul<T>
        + ops::Rem<Output = T>
        + ops::Shr<Output = T>
        + cmp::PartialOrd
        + One
        + Zero,
{
    // if m == 1 then
    //   return 0
    // end
    if m == T::one() {
        return T::zero();
    }

    // local r = 1
    // b = b % m
    let mut r = T::one();
    b = b % m;

    // while e > 0 do
    //   if e % 2 == 1 then
    //     r = (r*b) % m
    //   end
    //   b = (b*b) % m
    //   e = e >> 1     --use 'e = math.floor(e / 2)' on Lua 5.2 or older
    // end
    while e > T::zero() {
        if e % (T::one() + T::one()) == T::one() {
            r = (r * b) % m;
        }
        b = (b * b) % m;
        e = e >> T::one();
    }

    // return r
    r
}

/// Computes a single non-trivial (not necessarily prime) factor of `n`. `n` must be neither prime
/// nor a perfect square, and must be greater than 1. You most likely want to call `factorize()`
/// instead to fully factorize to a list of sorted prime factors.
///
/// Implemented using [Shank's Square Forms
/// Factorization](https://en.wikipedia.org/wiki/Shanks's_square_forms_factorization).
///
/// This is a direct adaptation of the C code at
/// <https://en.wikipedia.org/wiki/Shanks's_square_forms_factorization> in accordance with the CC
/// BY-SA 4.0 license at
/// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>.
///
/// ```
/// use euler::get_non_trivial_factor;
///
/// assert_eq!(get_non_trivial_factor(4), 2);
/// assert_eq!(get_non_trivial_factor(60), 12);
/// assert_eq!(get_non_trivial_factor(30_031), 59);
/// assert_eq!(get_non_trivial_factor(284_844_235), 1_885);
/// ```
pub fn get_non_trivial_factor(n: i64) -> i64 {
    let multiplier = vec![
        1,
        3,
        5,
        7,
        11,
        3 * 5,
        3 * 7,
        3 * 11,
        5 * 7,
        5 * 11,
        7 * 11,
        3 * 5 * 7,
        3 * 5 * 11,
        3 * 7 * 11,
        5 * 7 * 11,
        3 * 5 * 7 * 11,
    ];

    let s = isqrtceil(n);
    if s * s == n {
        return s;
    }

    for k in 0.. {
        if k >= multiplier.len() || n > i64::MAX / multiplier[k] {
            break;
        }

        let d = multiplier[k] * n;
        let p_o = d.isqrt();
        let big_b = 6 * (2 * s).isqrt();

        let mut p = p_o;
        let mut p_prev = p_o;
        let mut q = d - p_o * p_o;
        let mut q_prev = 1;
        let mut i = 2;
        let mut r = None;

        loop {
            if i >= big_b {
                break;
            }

            let b = (p_o + p) / q;
            p = b * q - p;

            let q2 = q;
            q = q_prev + b * (p_prev - p);

            let r2 = isqrtceil(q);
            r = Some(r2);

            if i % 2 == 0 && r2 * r2 == q {
                break;
            }

            q_prev = q2;
            p_prev = p;
            i += 1;
        }

        if i >= big_b {
            continue;
        }

        let r = r.unwrap();
        let b = (p_o - p) / r;
        p_prev = b * r + p;
        p = p_prev;
        q_prev = r;
        q = (d - p_prev * p_prev) / q_prev;

        loop {
            let b = (p_o + p) / q;
            p_prev = p;
            p = b * q - p;

            let q2 = q;
            q = q_prev + b * (p_prev - p);
            q_prev = q2;

            if p == p_prev {
                break;
            }
        }

        let r = gcd(n, q_prev);
        if r != 1 && r != n {
            return r;
        }
    }

    panic!("should not reach");
}

/// Returns the `ceil()` of the square root of `i`.
///
/// ```
/// use euler::isqrtceil;
///
/// assert_eq!(isqrtceil(2), 2);
/// assert_eq!(isqrtceil(4), 2);
/// assert_eq!(isqrtceil(50), 8);
/// assert_eq!(isqrtceil(100), 10);
/// ```
pub fn isqrtceil(i: i64) -> i64 {
    (i as f64).sqrt().ceil() as i64
}

/// Fully factorizes `n` into a sorted list of prime factors. `n` must be greater than 1.
///
/// ```
/// use euler::factorize;
///
/// assert_eq!(factorize(2), vec![2]);
/// assert_eq!(factorize(3), vec![3]);
/// assert_eq!(factorize(4), vec![2, 2]);
/// assert_eq!(factorize(5), vec![5]);
/// assert_eq!(factorize(6), vec![2, 3]);
/// assert_eq!(factorize(7), vec![7]);
/// assert_eq!(factorize(8), vec![2, 2, 2]);
/// assert_eq!(factorize(9), vec![3, 3]);
/// assert_eq!(factorize(80), vec![2, 2, 2, 2, 5]);
/// assert_eq!(factorize(243), vec![3, 3, 3, 3, 3]);
/// assert_eq!(factorize(360), vec![2, 2, 2, 3, 3, 5]);
/// assert_eq!(factorize(1_046), vec![2, 523]);
/// assert_eq!(factorize(30_031), vec![59, 509]);
/// assert_eq!(factorize(43_010), vec![2, 5, 11, 17, 23]);
/// assert_eq!(factorize(1_048_576), vec![2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]);
/// assert_eq!(factorize(5_336_100), vec![2, 2, 3, 3, 5, 5, 7, 7, 11, 11]);
/// assert_eq!(factorize(284_844_235), vec![5, 13, 29, 137, 1103]);
/// ```
pub fn factorize(n: i64) -> Vec<i64> {
    if n <= 1 {
        panic!("`n` must be greater than 1.");
    }

    // We could consider memoizing the results here as well.
    let mut factors = vec![n];
    let mut prime_factors = Vec::new();

    while let Some(c) = factors.pop() {
        let sqrt = perfect_sqrt(c);
        if let Some(sqrt) = sqrt {
            factors.push(sqrt);
            factors.push(sqrt);
            continue;
        }

        if is_prime(c.into()) {
            prime_factors.push(c);
            continue;
        }

        let f = get_non_trivial_factor(c);
        factors.push(f);
        factors.push(c / f);
    }

    prime_factors.sort();
    prime_factors
}

/// If `n` is a perfect square, returns `Some(n.isqrt())`. Otherwise returns `None`. Only valid for
/// strictly positive integers.
///
/// ```
/// use euler::perfect_sqrt;
///
/// assert_eq!(perfect_sqrt(1), Some(1));
/// assert_eq!(perfect_sqrt(2), None);
/// assert_eq!(perfect_sqrt(3), None);
/// assert_eq!(perfect_sqrt(4), Some(2));
/// assert_eq!(perfect_sqrt(5), None);
/// assert_eq!(perfect_sqrt(100), Some(10));
/// assert_eq!(perfect_sqrt(4096), Some(64));
/// ```
pub fn perfect_sqrt(n: i64) -> Option<i64> {
    if n <= 0 {
        panic!("can only compute sqrt of strictly positive numbers");
    }

    let sqrt = n.isqrt();
    if sqrt * sqrt == n { Some(sqrt) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_miller_test_s_d() {
        assert_eq!(miller_test_s_d(3), (1, 1));
        assert_eq!(miller_test_s_d(5), (2, 1));
        assert_eq!(miller_test_s_d(7), (1, 3));
        assert_eq!(miller_test_s_d(9), (3, 1));
        assert_eq!(miller_test_s_d(11), (1, 5));
        assert_eq!(miller_test_s_d(13), (2, 3));
        assert_eq!(miller_test_s_d(15), (1, 7));
        assert_eq!(miller_test_s_d(2_786_049), (8, 10_883));
        assert_eq!(miller_test_s_d(23_572_345), (3, 2_946_543));
    }
}
