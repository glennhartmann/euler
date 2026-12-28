use euler::{perfect_sqrt, prep_output, printwriteln};

use std::io::Write;

// We'll use the following diagram:
//
//
//              x
//             /|\
//            / | \
//           /  |  \
//          /   |   \
//      a  /    |    \  b
//        /     | f   \
//       /      |      \
//      /       |       \
//     /        |        \
//    /         |         \
//   +----------+----------+
//   |--- d ----|
//   |--------- c ---------|
//
//
// Where triangle `abc` is almost-equilateral, with a == b, and (a == c + 1 || a == c - 1), having
// a, b, c being integers. Triangle `afd` is a right-angle triangle with a hypotenuse of `a`.
//
// We know the following facts:
//
// * Area_abc = Base * Height / 2
//            = c * f / 2
//
// * d^2 + f^2 = a^2
//         f^2 = a^2 - d^2
//           f = sqrt(a^2 - d^2)
//
//
// We need `Area_abc` to be an integer, so we need `f` to be rational, at the very least.
// Fortunately we know that "The square root of x is rational if and only if x is a rational number
// that can be represented as a ratio of two perfect squares" (copied directly from
// <https://en.wikipedia.org/wiki/Square_root#Properties_and_uses> in accordance with the CC BY-SA
// 4.0 license at
// <https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License>).
//
// In other words, for `Area_abc` to be an integer, `a^2 - d^2` must be a perfect square (which
// also implies that `c` must be even, since `d = c / 2`).
//
// Finally, because of the `/ 2`, `Area_abc` will only be an integer if `c` is even or `f` is even
// (or both). Since we already know from above that `c` must be even, this constraint goes away.
//
// So, to summarize, an almost-equilateral triangle will have an integer area exactly when both of
// the following are true:
//
// * `c` is even (technically redundant, but makes it easier to check)
// * `a^2 - (c / 2)^2` is a perfect square
//
/// An "almost equilateral" triangle, as defined at https://projecteuler.net/problem=94.
struct AlmostEquilateralTriangle {
    /// The length of sides `a` and `b`.
    ab: i64,

    /// The length of side `c`.
    c: i64,
}

impl AlmostEquilateralTriangle {
    /// Returns both possible `AlmostEquilateralTriangle`s for the given value of `ab`. Note that
    /// they are not guaranteed to be valid.
    fn new_pair(ab: i64) -> (Self, Self) {
        (
            AlmostEquilateralTriangle { ab, c: ab + 1 },
            AlmostEquilateralTriangle { ab, c: ab - 1 },
        )
    }

    /// Returns `true` when the given `AlmostEquilateralTriangle` is valid (ie, all of its sides
    /// and its area are all greater than 0).
    fn is_valid(&self) -> bool {
        // Both "triagles" where a == b == 1 (ie, c == 0 or c == 2) are impossible.
        self.ab > 1 && self.c > 0
    }

    /// Returns the perimiter of the `AlmostEquilateralTriangle`.
    fn perimiter(&self) -> i64 {
        self.ab * 2 + self.c
    }

    /// Determines if the `AlmostEquilateralTriangle` has an integral area.
    fn area_is_integral(&self) -> bool {
        self.c % 2 == 0 && perfect_sqrt(self.ab * self.ab - self.c * self.c / 4).is_some()
    }
}

// TODO: This gets the correct answer, but runs pretty slowly. Find a way to generate triangles
// without just looping through every possible `ab`.
pub fn run() {
    let mut writer = prep_output(94).unwrap();

    let mut total = 0;
    for i in 1.. {
        let (t1, t2) = AlmostEquilateralTriangle::new_pair(i);

        let mut sum = |t: &AlmostEquilateralTriangle| -> bool {
            let p = t.perimiter();
            if p > 1_000_000_000 {
                return true;
            }

            if t.is_valid() && t.area_is_integral() {
                total += t.perimiter();
            }

            false
        };

        if sum(&t1) || sum(&t2) {
            break;
        }
    }

    printwriteln!(writer, "{}", total).unwrap();
}
