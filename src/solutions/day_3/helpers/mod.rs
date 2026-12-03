use crate::solutions::day_3::Grid;

pub struct GridIterator<'a>{
  next: (usize, usize),
  grid: &'a Grid,
  err: bool
}
impl<'a> GridIterator<'a> {
  pub fn new(grid: &'a Grid) -> GridIterator<'a>{
    GridIterator{
      grid,
      next:(0,0),
      err: false
    }
  }
}
impl<'a> Iterator for GridIterator<'a>{
    type Item = bool;

    fn next(&mut self) -> Option<Self::Item> {
      if self.err { return None; }
      let (x, y) = self.next;
      let new_next = if x == self.grid.width-1{
        (0, y+1)
      } else{
        (x+1, y)
      };
      let (_, new_next_y) = new_next;
      self.next = new_next;
      if new_next_y == self.grid.height { self.err = true;}
      self.grid.at(x, y).ok()
    }
}
