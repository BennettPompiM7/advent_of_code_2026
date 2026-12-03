use std::fs;

fn process_input() -> Vec<usize>{
  let input_string = fs::read_to_string("src/solutions/day_2/input.txt").unwrap();
  input_string.trim().to_owned().chars().map(|c| -> usize {
    match c {
      'r' => 0,
      'o' => 1,
      'y' => 2,
      'g' => 3,
      'b' => 4,
      'v' => 5,
      _ => {
        println!("{}", c);
        panic!("Invalid character!")}

    }
  }).collect()
}
fn eval_plan(plan: &Vec<usize>) -> usize{
  let mut total: usize = 0;
  let mut curr = 0;
  for &next_node in plan {
          if next_node > curr { total += next_node - curr; }
          else { total += 6 - curr + next_node; }
          curr = next_node;
  }

  total
}
fn max_plan(plan: &Vec<usize>)-> Vec<usize>{
  let mut counts: [usize; 6] = [0;6];
  plan.iter().for_each(|n| counts[*n] += 1);
  let mut result: Vec<usize> = Vec::new();
  for _ in 0..counts[0]{
    result.push(0);
  }
  for i in (1..=5).rev(){
    // println!("{}", i);
    for _ in 0..counts[i]{
      result.push(i);
    }
  }

  result
}
pub fn solve() -> (usize,usize){
  let plan = process_input();
  return (eval_plan(&plan), eval_plan(&max_plan(&plan)));
}
