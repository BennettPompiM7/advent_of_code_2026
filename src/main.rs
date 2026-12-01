use crate::solutions::day_1;

pub mod solutions;
const DAY_1: &'static str = "src/solutions/day_1/input.txt";

fn main() {
    println!("{:?}",day_1::solve(DAY_1));
}
