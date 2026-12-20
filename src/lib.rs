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

/// Computes the value of the ith fibonacci number, where we we define fib(0) = 1 and fib(1) = 1.
/// Use this function if you just want a single fibonacci number, or `fib_buf()` if you'll be
/// querying for many fibonacci numbers.
///
/// ```
/// use euler::fib;
///
/// assert_eq!(fib(0), 1);
/// assert_eq!(fib(1), 1);
/// assert_eq!(fib(2), 2);
/// assert_eq!(fib(3), 3);
/// assert_eq!(fib(4), 5);
/// assert_eq!(fib(5), 8);
/// assert_eq!(fib(6), 13);
/// assert_eq!(fib(19), 6765);
/// ```
pub fn fib(i: usize) -> i64 {
    if i == 0 || i == 1 {
        return 1;
    }

    let mut curr = None;
    let mut prev = 1;
    let mut prev_prev = 1;
    for _ in 2..=i {
        curr = Some(prev + prev_prev);
        prev_prev = prev;
        prev = curr.unwrap();
    }

    curr.unwrap()
}

/// Computes the value of the ith fibonacci number, where we we define fib(0) = 1 and fib(1) = 1.
/// Use this function if you'll be querying for many fibonacci numbers, or `fib()` if you just want
/// a single fibonacci number. `mem` must be of size at least `i + 1`.
///
/// ```
/// use euler::fib_buf;
///
/// let mut v = vec![None; 20];
///
/// assert_eq!(fib_buf(&mut v, 0), 1);
/// assert_eq!(fib_buf(&mut v, 1), 1);
/// assert_eq!(fib_buf(&mut v, 2), 2);
/// assert_eq!(fib_buf(&mut v, 3), 3);
/// assert_eq!(fib_buf(&mut v, 4), 5);
/// assert_eq!(fib_buf(&mut v, 5), 8);
/// assert_eq!(fib_buf(&mut v, 6), 13);
/// assert_eq!(fib_buf(&mut v, 19), 6765);
/// ```
pub fn fib_buf(mem: &mut [Option<i64>], i: usize) -> i64 {
    if i == 0 || i == 1 {
        return 1;
    }
    mem[0] = Some(1);
    mem[1] = Some(1);

    let mut stack = vec![i];
    while !stack.is_empty() {
        let curr_index = *stack.last().unwrap();
        if mem[curr_index].is_some() {
            stack.pop();
            continue;
        }

        let Some(prev_val) = mem[curr_index - 1] else {
            stack.push(curr_index - 1);
            continue;
        };
        let Some(prev_prev_val) = mem[curr_index - 2] else {
            stack.push(curr_index - 2);
            continue;
        };

        stack.pop();
        mem[curr_index] = Some(prev_val + prev_prev_val);
    }

    mem[i].unwrap()
}

/// Determines whether a string is a [palindrome](https://en.wikipedia.org/wiki/Palindrome).
///
/// ```
/// use euler::is_palindrome_bytes;
///
/// assert!(is_palindrome_bytes(""));
/// assert!(is_palindrome_bytes("1"));
/// assert!(is_palindrome_bytes("11"));
/// assert!(is_palindrome_bytes("101"));
/// assert!(is_palindrome_bytes("1001"));
/// assert!(is_palindrome_bytes("10201"));
/// assert!(!is_palindrome_bytes("12"));
/// assert!(!is_palindrome_bytes("102"));
/// assert!(!is_palindrome_bytes("1021"));
/// assert!(!is_palindrome_bytes("10221"));
/// ```
pub fn is_palindrome_bytes(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }

    let b = s.as_bytes();
    let middle = b.len() / 2;
    for i in 0..middle {
        if b[i] != b[b.len() - 1 - i] {
            return false;
        }
    }
    true
}
