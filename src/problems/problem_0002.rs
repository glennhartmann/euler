use euler::{Fibber, prep_output, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(2).unwrap();

    let mut sum = 0;
    let mut i = 0;
    let mut f = Fibber::new(0);
    loop {
        f.expand_by(1);
        let curr = f.fib(i);
        if curr > 4_000_000 {
            break;
        }

        if curr % 2 == 0 {
            sum += curr;
        }

        i += 1;
    }

    printwriteln!(writer, "{}", sum).unwrap();
}
