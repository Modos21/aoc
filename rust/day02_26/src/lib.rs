mod task;

#[cfg(test)]
mod tests {
    use crate::task;
    use crate::task::Color::*;

    #[test]
    fn test_dist_equal_color() {
        assert_eq!(6, task::dist_to_color(&Red, &Red));
        assert_eq!(6, task::dist_to_color(&Orange, &Orange));
        assert_eq!(6, task::dist_to_color(&Yellow, &Yellow));
        assert_eq!(6, task::dist_to_color(&Green, &Green));
        assert_eq!(6, task::dist_to_color(&Blue, &Blue));
        assert_eq!(6, task::dist_to_color(&Violet, &Violet));
    }

    #[test]
    fn test_dist_1() {
        assert_eq!(1, task::dist_to_color(&Red, &Orange));
        assert_eq!(1, task::dist_to_color(&Orange, &Yellow));
        assert_eq!(1, task::dist_to_color(&Yellow, &Green));
        assert_eq!(1, task::dist_to_color(&Green, &Blue));
        assert_eq!(1, task::dist_to_color(&Blue, &Violet));
        assert_eq!(1, task::dist_to_color(&Violet, &Red));
    }

    #[test]
    fn test_dist_3_loop_around() {
        assert_eq!(3, task::dist_to_color(&Violet, &Yellow));
    }
}
