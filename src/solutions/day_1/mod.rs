use std::fs;
use std::collections::HashMap;
fn mult(entries:&[u32]) -> u32{
  entries.iter().product()
}
pub fn solve(path: &str) -> (u32, u32){
  let contents = fs::read_to_string(path).unwrap();
  let input_nums: Vec<u32> = contents
      .lines()
      .map(|s| s.parse().unwrap())
      .collect();
  let mut counts: HashMap<u32,u32> = HashMap::new();
  input_nums.into_iter().for_each(|n| {
    match counts.get(&n) {
      Some(count) => {counts.insert(n, count+1);},
      None => {counts.insert(n, 1);}
    }
  });
  let mut entries: Vec<(u32, u32)> = counts.into_iter().collect();
  entries.sort_by(|a,b| b.1.cmp(&a.1));
  let mapped: Vec<u32> = entries.iter().map(|e| e.0).collect();
  let first = &mapped[..3];
  let last = &mapped[entries.len() - 3..];
  (mult(first), mult(last))



}
