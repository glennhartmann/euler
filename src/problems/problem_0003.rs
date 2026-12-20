use euler::{prep_output, primes_up_to, printwriteln};

use std::{cmp::max, io::Write};

pub fn run() {
    let mut writer = prep_output(3).unwrap();

    let mut c: usize = 600851475143;
    let primes = primes_up_to(c.isqrt());
    let mut m = 0;

    for p in primes {
        let (q, r) = (c / p, c % p);
        if r == 0 {
            m = max(m, p);
            c = q;
        }
    }

    printwriteln!(writer, "{}", m).unwrap();
}
