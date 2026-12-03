use std::fs;
pub mod helpers;
use helpers::GridIterator;


#[derive(Debug)]
pub struct Grid{
  pub width: usize,
  pub height: usize,
  grid: Vec<bool>
}
impl Grid{
  pub fn iter(&self) -> GridIterator<'_>{
    GridIterator::new(self)
  }
  fn from_input(input: &String) -> Grid{
    let width = input.find('\n').unwrap();
    let height = input.len() / (width + 1);
    let grid = input.chars().filter_map( |c|-> Option<bool> {
      match c {
        '#' =>  Some(true),
        '.' =>  Some(false),
        '\n' => None,
        _ => panic!()
      }
    }
    ).collect();
    Grid {
      width: width,
      height: height,
      grid:grid,
    }

  }

  fn at(&self, x: usize, y: usize) -> Result<bool, &str>{
    if x >= self.width  { return Err("Width Exceeded") };
    if y >= self.height  { return Err("Height Exceeded") }
    let idx = y*self.width + x;
    return Ok(self.grid.get(idx).copied().unwrap());
  }
  fn square(&self, x: usize, y: usize, len: usize) -> Result<bool, &str>{
    /*let (ul, ur, bl, br)*/
    let corners: Result<Vec<bool>, &str> = [self.at(x,y),self.at(x+len,y),self.at(x,y+len),self.at(x+len,y+len)].into_iter().collect();
    let corners = corners?;
    return corners.into_iter().reduce(|v, acc| -> bool {v && acc}).ok_or("Err");
  }
}

fn process_input() -> String{
  fs::read_to_string("src/solutions/day_3/input.txt").unwrap()
}
fn count_squares(grid: &Grid) -> u32{
  grid.iter()
    .enumerate()
    .filter(|&(_, filled)| filled)
    .map(|(idx, _)| {
      let (x, y) = (idx % grid.width, idx / grid.width);
      // largest side length that keeps the far corner on the grid
      let max_len = (grid.width - 1 - x).min(grid.height - 1 - y);
      (1..=max_len).filter(|&len| grid.square(x, y, len) == Ok(true)).count() as u32
    })
    .sum()
}
pub fn solve()->u32{
  let input = process_input();
  let grid = Grid::from_input(&input);
  count_squares(&grid)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn grid(s: &str) -> Grid{
    Grid::from_input(&s.to_string())
  }

  #[test]
  fn iterator_visits_every_cell_in_order(){
    let g = grid("#.\n.#\n");
    assert_eq!(g.iter().collect::<Vec<_>>(), vec![true, false, false, true]);
  }

  #[test]
  fn counts_single_corner_square(){
    assert_eq!(count_squares(&grid("#...#\n.....\n.....\n.....\n#...#\n")), 1);
  }

  #[test]
  fn counts_nested_and_overlapping_squares(){
    // full 3x3: four 1-squares + one 2-square
    assert_eq!(count_squares(&grid("###\n###\n###\n")), 5);
  }

  #[test]
  fn ignores_incomplete_squares(){
    assert_eq!(count_squares(&grid("##\n#.\n")), 0);
  }
}
