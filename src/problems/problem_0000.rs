use euler::{prep_output, printwriteln};

use std::io::Write;

const NUM_SQUARES: i64 = 617_000;

pub fn run() {
    let mut writer = prep_output(0).unwrap();

    let mut total = 0;
    for i in 1..=NUM_SQUARES {
        let sq = i * i;
        if sq % 2 == 1 {
            total += sq;
        }
    }

    printwriteln!(writer, "{}", total).unwrap();
}
