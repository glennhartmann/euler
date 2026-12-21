use euler::{prep_output, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(5).unwrap();

    let mut smallest = 0;
    for i in 20.. {
        if is_divisible(i) {
            smallest = i;
            break;
        }
    }

    printwriteln!(writer, "{}", smallest).unwrap();
}

fn is_divisible(i: i64) -> bool {
    for j in 2..=20 {
        if i % j != 0 {
            return false;
        }
    }

    true
}
