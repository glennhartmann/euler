const NUM_SQUARES: i64 = 617_000;

fn main() {
    let mut total = 0;
    for i in 1..=NUM_SQUARES {
        let sq = i * i;
        if sq % 2 == 1 {
            total += sq;
        }
    }
    println!("{}", total);
}
