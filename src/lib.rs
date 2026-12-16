use std::{fs::File, io::BufWriter};

#[macro_export]
macro_rules! printwriteln {
    ($writer:expr, $fmt:literal) => {
        {
            println!($fmt);
            writeln!($writer, $fmt)
        }
    };
    ($writer:expr, $fmt:literal, $($args:expr),+) => {
        {
            println!($fmt, $($args),+);
            writeln!($writer, $fmt, $($args),+)
        }
    };
}

pub fn prep_output(problem: u16) -> anyhow::Result<BufWriter<File>> {
    const OUTPUTS_DIR: &str = "outputs";

    let write_file = File::create(format!("{}/{:04}.txt", OUTPUTS_DIR, problem))?;
    let writer = BufWriter::new(write_file);

    Ok(writer)
}
