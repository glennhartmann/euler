use euler::{is_prime_up_to, is_prime_up_to_to_primes_up_to, prep_output, printwriteln};

use std::io::Write;

const MAX_PRIME: usize = 999_999;

#[derive(Clone, Copy, Debug)]
struct PrimeAndLen {
    prime: usize,
    len: usize,
}

pub fn run() {
    let mut writer = prep_output(50).unwrap();

    let is_prime = is_prime_up_to(MAX_PRIME);
    let primes = is_prime_up_to_to_primes_up_to(&is_prime);

    let mut max: Option<PrimeAndLen> = None;
    for i in 0..primes.len() {
        let pair = longest_consecutive_starting_with(&is_prime, &primes, i);
        let Some(pair) = pair else { continue };
        max = max_option_prime_and_len(&max, &pair);
    }

    printwriteln!(writer, "{}", max.unwrap().prime).unwrap();
}

fn longest_consecutive_starting_with(
    is_prime: &[bool],
    primes: &[usize],
    i: usize,
) -> Option<PrimeAndLen> {
    let mut curr = 0;
    let mut longest: Option<PrimeAndLen> = None;
    for (j, &prime) in primes[i..].iter().enumerate() {
        curr += prime;

        if curr > MAX_PRIME {
            break;
        }

        if is_prime[curr] {
            let pair = PrimeAndLen {
                prime: curr,
                len: j + 1,
            };
            longest = max_option_prime_and_len(&longest, &pair);
        }
    }

    longest
}

fn max_option_prime_and_len(
    left: &Option<PrimeAndLen>,
    right: &PrimeAndLen,
) -> Option<PrimeAndLen> {
    Some(left.map_or_else(
        || *right,
        |orig| if right.len > orig.len { *right } else { orig },
    ))
}
