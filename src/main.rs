use crate::solutions::day_1;
use crate::solutions::day_2;
use crate::solutions::day_3;

pub mod solutions;
const DAY_1: &'static str = "src/solutions/day_1/input.txt";

fn main() {
    println!("{:?}",day_1::solve(DAY_1));
    println!("{:?}",day_2::solve());
    println!("{:?}",day_3::solve());
}
