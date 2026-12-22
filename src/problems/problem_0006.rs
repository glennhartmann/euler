use euler::{prep_output, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(6).unwrap();

    let mut sum = 0;
    let mut sum_of_squares = 0;

    for i in 1..=100 {
        sum += i;
        sum_of_squares += i * i;
    }

    let square_of_sum = sum * sum;
    let diff = square_of_sum - sum_of_squares;

    printwriteln!(writer, "{}", diff).unwrap();
}
