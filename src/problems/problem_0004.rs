use euler::{is_palindrome_bytes, prep_output, printwriteln};

use std::{cmp::max, io::Write};

pub fn run() {
    let mut writer = prep_output(4).unwrap();

    let mut max_product = 0;
    for a in 100..=999 {
        for b in 100..=999 {
            let product = a * b;
            if is_palindrome_bytes(&product.to_string()) {
                max_product = max(max_product, a * b);
            }
        }
    }

    printwriteln!(writer, "{}", max_product).unwrap();
}
