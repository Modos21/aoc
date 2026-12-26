mod task;

#[cfg(test)]
mod tests {
    use crate::task::{Grid, check_squares_from_pos};
    use std::str::FromStr;
    use framework::testfile;

    #[test]
    fn test_small_grid_2_squares() {
        let src = testfile!("test1");

        let grid = Grid::from_str(src).expect("failed to make grid from source string");

        assert_eq!(2, check_squares_from_pos(&grid.grid, (0, 0), 5, 5));
    }
}
