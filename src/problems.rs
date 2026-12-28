mod problem_0000;
mod problem_0001;
mod problem_0002;
mod problem_0003;
mod problem_0004;
mod problem_0005;
mod problem_0006;
mod problem_0007;
mod problem_0008;
mod problem_0009;
mod problem_0010;
mod problem_0019;
mod problem_0050;
mod problem_0094;

pub fn run(problem: u16) {
    match problem {
        0 => problem_0000::run(),
        1 => problem_0001::run(),
        2 => problem_0002::run(),
        3 => problem_0003::run(),
        4 => problem_0004::run(),
        5 => problem_0005::run(),
        6 => problem_0006::run(),
        7 => problem_0007::run(),
        8 => problem_0008::run(),
        9 => problem_0009::run(),
        10 => problem_0010::run(),
        19 => problem_0019::run(),
        50 => problem_0050::run(),
        94 => problem_0094::run(),
        _ => unimplemented!(),
    };
}
