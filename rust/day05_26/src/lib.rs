mod task;

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use crate::task::{to_octal, Button, Buttons, replace_digits, transform};

    fn transform_all(num: u32, buttons: &[Button]) -> u32 {
        let mut num = num;
        for &button in buttons {
            num = transform(num, button);
        }
        num
    }

    #[test]
    fn test_correct_parsing() {
        let str = "[3] [*2] [/2] [0->9] [oct] [bksp]";

        let exp = vec![
            Button::Append(3),
            Button::Multiply(2),
            Button::Divide(2),
            Button::Replace { from: 0, to: 9 },
            Button::Octal,
            Button::Backspace,
        ];

        let res = Buttons::from_str(str).expect("Failed to parse input into buttons");

        assert_eq!(exp, res.0);
    }

    #[test]
    fn test_my_input() {
        let str = "[1->9] [*6] [6] [*9] [oct] [3] [bksp] [0->9] [/2]";

        let exp = vec![
            Button::Replace { from: 1, to: 9 },
            Button::Multiply(6),
            Button::Append(6),
            Button::Multiply(9),
            Button::Octal,
            Button::Append(3),
            Button::Backspace,
            Button::Replace { from: 0, to: 9 },
            Button::Divide(2),
        ];

        let res = Buttons::from_str(str).expect("Failed to parse input into buttons");

        assert_eq!(exp, res.0);
    }

    #[test]
    fn test_to_octal_9() {
        assert_eq!(to_octal(9), 11);
    }

    #[test]
    fn test_octal_0() {
        assert_eq!(to_octal(0), 0);
    }

    #[test]
    fn test_to_octal_11() {
        assert_eq!(to_octal(11), 13);
    }

    #[test]
    fn test_to_octal_81() {
        assert_eq!(to_octal(81), 121);
    }

    #[test]
    fn test_replace_digits_1_9() {
        assert_eq!(replace_digits(81, 1, 9), 89);
    }

    #[test]
    fn test_replace_digits_0_9() {
        assert_eq!(replace_digits(100, 0, 9), 199);
    }

    #[test]
    fn test_make_num_44() {
        let btns = vec![Button::Append(3), Button::Append(6), Button::Octal];

        assert_eq!(transform_all(0, &btns), 44);
    }
}