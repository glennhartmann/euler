use std::{fs::File, io::BufWriter};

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

/// Computes the value of the ith fibonacci number, where we we define fib(0) = 1 and fib(1) = 1.
/// Use this function if you just want a single fibonacci number, or `fib_buf()` if you'll be
/// querying for many fibonacci numbers.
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

/// Computes the value of the ith fibonacci number, where we we define fib(0) = 1 and fib(1) = 1.
/// Use this function if you'll be querying for many fibonacci numbers, or `fib()` if you just want
/// a single fibonacci number. `mem` must be of size at least `i + 1`.
///
/// ```
/// use euler::fib_buf;
///
/// let mut v = vec![None; 20];
///
/// assert_eq!(fib_buf(&mut v, 0), 1);
/// assert_eq!(fib_buf(&mut v, 1), 1);
/// assert_eq!(fib_buf(&mut v, 2), 2);
/// assert_eq!(fib_buf(&mut v, 3), 3);
/// assert_eq!(fib_buf(&mut v, 4), 5);
/// assert_eq!(fib_buf(&mut v, 5), 8);
/// assert_eq!(fib_buf(&mut v, 6), 13);
/// assert_eq!(fib_buf(&mut v, 19), 6765);
/// ```
pub fn fib_buf(mem: &mut [Option<i64>], i: usize) -> i64 {
    if i == 0 || i == 1 {
        return 1;
    }
    mem[0] = Some(1);
    mem[1] = Some(1);

    let mut stack = vec![i];
    while !stack.is_empty() {
        let curr_index = *stack.last().unwrap();
        if mem[curr_index].is_some() {
            stack.pop();
            continue;
        }

        let Some(prev_val) = mem[curr_index - 1] else {
            stack.push(curr_index - 1);
            continue;
        };
        let Some(prev_prev_val) = mem[curr_index - 2] else {
            stack.push(curr_index - 2);
            continue;
        };

        stack.pop();
        mem[curr_index] = Some(prev_val + prev_prev_val);
    }

    mem[i].unwrap()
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

// Most comments in this function are copied directly from the pseudocode algorithm at
// https://en.wikipedia.org/wiki/Sieve_of_Atkin in accordance with the CC BY-SA 4.0 license at
// https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License.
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

    // // set of wheel "hit" positions for a 2/3/5 wheel rolled twice as per the Atkin algorithm
    // s ← {1,7,11,13,17,19,23,29,31,37,41,43,47,49,53,59}
    let s = sieve_of_atkins_s();

    // // Initialize the sieve with enough wheels to include limit:
    // for n ← 60 × w + x where w ∈ {0,1,...,limit ÷ 60}, x ∈ s:
    //     is_prime(n) ← false
    for w in 0..=(limit / 60) {
        for x in s.iter() {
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
        for x in s.iter() {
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
                for x in s.iter() {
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

/// Description below is copied directly from the pseudocode algorithm at
/// https://en.wikipedia.org/wiki/Sieve_of_Atkin in accordance with the CC BY-SA 4.0 license at
/// https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License.
///
/// > // set of wheel "hit" positions for a 2/3/5 wheel rolled twice as per the Atkin algorithm
/// > s ← {1,7,11,13,17,19,23,29,31,37,41,43,47,49,53,59}
fn sieve_of_atkins_s() -> Vec<usize> {
    vec![1, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 49, 53, 59]
}

/// This can be reused for all 3 parts of Step 3 of the Sieve of Atkins. For example, below is a
/// description of Step 3.1, copied directly from the pseudocode algorithm at
/// https://en.wikipedia.org/wiki/Sieve_of_Atkin in accordance with the CC BY-SA 4.0 license at
/// https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License.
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

/// Returns a `Vec<usize>` all primes in order up to (and including) `limit`. Implemented using the
/// [Sieve of Atkin](https://en.wikipedia.org/wiki/Sieve_of_Atkin).
///
/// ```
/// use euler::primes_up_to;
///
/// assert_eq!(
///     primes_up_to(200),
///     vec![
///         2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
///         89, 97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179,
///         181, 191, 193, 197, 199
///     ]
/// );
/// ```
pub fn primes_up_to(limit: usize) -> Vec<usize> {
    // Comment below is copied directly from the pseudocode algorithm at
    // https://en.wikipedia.org/wiki/Sieve_of_Atkin in accordance with the CC BY-SA 4.0 license at
    // https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License.
    //
    // // one sweep to produce a sequential list of primes up to limit:
    // output 2, 3, 5
    // for 7 ≤ n ≤ limit, n ← 60 × w + x where w ∈ {0,1,...}, x ∈ s:
    //     if is_prime(n): output n
    let s = sieve_of_atkins_s();

    let mut v = vec![2, 3, 5];
    let is_prime = is_prime_up_to(limit);

    'outer: for w in 0.. {
        for x in s.iter() {
            let n = 60 * w + x;
            if n < 7 {
                continue;
            }
            if n > limit {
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

    v.truncate(limit);
    v
}
