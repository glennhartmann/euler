use euler::{prep_output, printwriteln};

use std::io::Write;

pub fn run() {
    let mut writer = prep_output(9).unwrap();

    let mut product = None;
    'loop_a: for a in 1..1000 {
        for b in 1..1000 {
            if a + b >= 1000 {
                break;
            }

            let c = 1000 - a - b;
            if a * a + b * b == c * c {
                product = Some(a * b * c);
                break 'loop_a;
            }
        }
    }

    printwriteln!(writer, "{}", product.unwrap()).unwrap();
}
