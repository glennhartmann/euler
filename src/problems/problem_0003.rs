use euler::{factorize, prep_output, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(3).unwrap();

    let f = factorize(600851475143);
    let m = f.last().unwrap();

    printwriteln!(writer, "{}", m).unwrap();
}
