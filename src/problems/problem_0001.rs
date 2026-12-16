use euler::{prep_output, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(1).unwrap();

    let mut sum = 0;

    for i in 3..1000 {
        if i % 3 == 0 || i % 5 == 0 {
            sum += i;
        }
    }

    printwriteln!(writer, "{}", sum).unwrap();
}
