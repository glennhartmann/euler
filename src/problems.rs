mod problem_0000;
mod problem_0001;
mod problem_0002;

pub fn run(problem: u16) {
    match problem {
        0 => problem_0000::run(),
        1 => problem_0001::run(),
        2 => problem_0002::run(),
        _ => unimplemented!(),
    };
}
