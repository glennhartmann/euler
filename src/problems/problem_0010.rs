use euler::{prep_output, primes_up_to, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(10).unwrap();

    let primes = primes_up_to(1_999_999);
    let sum: usize = primes.into_iter().sum();

    printwriteln!(writer, "{}", sum).unwrap();
}
