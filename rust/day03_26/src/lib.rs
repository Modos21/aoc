mod task;

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use crate::task::{Day03, Grid};
    use framework::{Part, Solution, testfile};

    #[test]
    fn test_small_grid_2_squares_from_0_0() {
        if let Some(n) = Day03::part_one(Grid::from_str(testfile!("test1")).unwrap()) {
            assert_eq!(2, n);
        }
    }

    #[test]
    fn test_all_squares_example_1() {
        let src = testfile!("test2");

        if let Some(n) = Day03::run(Part::Two, src) {
            assert_eq!(6, n);
        }
    }

    #[test]
    fn test_all_squares_example_2() {
        let src = testfile!("test2_rotated");

        if let Some(n) = Day03::run(Part::Two, src) {
            assert_eq!(6, n);
        }
    }

    #[test]
    fn test_all_squares_example_3() {
        let src = testfile!("test3");

        if let Some(n) = Day03::run(Part::Two, src) {
            assert_eq!(5, n);
        }
    }

    #[test]
    fn test_all_squares_example_4() {
        let src = testfile!("test4");

        if let Some(n) = Day03::run(Part::Two, src) {
            assert_eq!(196, n);
        }
    }
}
