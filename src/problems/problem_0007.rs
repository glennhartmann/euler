use euler::{prep_output, primes_up_to, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(7).unwrap();

    // According to an approximation to the prime-counting function
    // (https://en.wikipedia.org/wiki/Prime-counting_function), the number of primes under `x` is
    // roughly equal to `x / log(x)` (where `log(x)` is the natural logarithm of `x`). From a bit
    // of trial and error, `y` is over `10,001` when x is `120,000`. We'll double that just to be
    // safe.
    let primes = primes_up_to(240_000);

    // `primes[0]` is the first prime, not the "0th", so `primes[10_000]` is the 10,001st prime.
    let ten_thousand_first_prime = primes[10_000];

    printwriteln!(writer, "{}", ten_thousand_first_prime).unwrap();
}
