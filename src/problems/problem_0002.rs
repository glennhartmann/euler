use euler::{fib_buf, prep_output, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(2).unwrap();

    let mut sum = 0;
    let mut i = 0;
    let mut mem = Vec::new();
    loop {
        mem.push(None);
        let curr = fib_buf(&mut mem, i);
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
