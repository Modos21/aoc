extern crate alloc;

mod task;

#[cfg(test)]
mod tests {
    use crate::task::Color::*;
    use crate::task::{smallest_fitting_chunk_size};

    #[test]
    fn test_fitting_chunk_size() {
        let data = [Red, Empty, Empty, Blue, Red, Blue];

        assert_eq!(smallest_fitting_chunk_size(&data), 2);
    }

    #[test]
    fn test_non_fitting_chunk_size() {
        let data = [Red, Empty, Empty, Empty, Blue, Empty];

        assert_eq!(smallest_fitting_chunk_size(&data), 3);
    }

    #[test]
    fn test_fitting_size_all_empty() {
        let data = [Empty, Empty, Empty];

        assert_eq!(smallest_fitting_chunk_size(&data), 1);
    }

    #[test]
    fn test_fitting_size_all_empty_but_one() {
        let data = [Empty, Empty, Blue];

        assert_eq!(smallest_fitting_chunk_size(&data), 1);
    }

    #[test]
    fn test_fitting_size_all_empty_but_two() {
        let data = [Empty, Red, Blue];

        assert_eq!(smallest_fitting_chunk_size(&data), 2);
    }

    #[test]
    fn test_example_1() {
        let data = [Red, Green, Blue, Red, Green, Blue, Red, Green, Blue, Red];

        assert_eq!(smallest_fitting_chunk_size(&data), 3);
    }

    #[test]
    fn test_example_2() {
        let data = [Empty, Red, Violet];

        assert_eq!(smallest_fitting_chunk_size(&data), 2);
    }

    #[test]
    fn test_example_3() {
        let data = [Orange, Empty, Empty, Violet, Empty, Empty, Empty, Yellow];

        assert_eq!(smallest_fitting_chunk_size(&data), 5);
    }
}