use framework::Solution;
use std::collections::HashSet;
use std::str::FromStr;

#[allow(unused)]
pub(crate) struct Day05;

#[allow(unused)]
pub(crate) struct Buttons(pub Vec<Button>);

#[allow(unused)]
#[derive(PartialEq, Copy, Clone, Debug)]
pub(crate) enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { from: u8, to: u8 },
    Octal,
    Backspace,
}

impl FromStr for Buttons {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut buttons = vec![];

        for str in s.split(" ") {
            let content = str.strip_prefix("[").unwrap().strip_suffix("]").unwrap();

            match content {
                "oct" => buttons.push(Button::Octal),
                "bksp" => buttons.push(Button::Backspace),
                s => match s {
                    s if s.starts_with("*") => {
                        let num = u8::from_str(&s[1..]).expect("failed to parse digit");
                        buttons.push(Button::Multiply(num));
                    }
                    s if s.starts_with("/") => {
                        let num = u8::from_str(&s[1..]).expect("failed to parse digit");
                        buttons.push(Button::Divide(num));
                    }
                    s if s.len() == 1 => {
                        let num = u8::from_str(s).expect("failed to parse digit");
                        buttons.push(Button::Append(num));
                    }
                    s if s.len() == 4 => {
                        let num1 = u8::from_str(&s[0..1]).expect("failed to parse digit");
                        let num2 = u8::from_str(&s[3..]).expect("failed to parse digit");
                        buttons.push(Button::Replace {
                            from: num1,
                            to: num2,
                        });
                    }
                    s => panic!("Unknown char sequence: `{s}`"),
                },
            }
        }

        Ok(Buttons(buttons))
    }
}

impl Solution for Day05 {
    type ParsedInput = Buttons;
    type ResultType = u32;

    fn part_one(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let buttons = input.0;
        let mut possible_nums: HashSet<u32> = HashSet::new();

        for &button in &buttons {
            if let Button::Append(_) | Button::Replace { .. } = button {
                // start the sum with pressing just the button
                let num_1 = transform(0, button);
                possible_nums.insert(num_1);

                for &button2 in &buttons {
                    // a backspace as the 2nd input would simply remove the appended digit
                    // and make it 0 again, so we can filter those out
                    if button2 == Button::Backspace { continue }

                    let num_2 = transform(num_1, button2);
                    possible_nums.insert(num_2);

                    for &button3 in &buttons {
                        let num_3 = transform(num_2, button3);
                        possible_nums.insert(num_3);
                    }
                }
            }
        }

        let sum: u32 = possible_nums.iter().sum();

        Some(sum)
    }

    fn part_two(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let buttons = input.0;
        let mut reachable = [false; 10_000];
        let mut queue = [0u32; 10_000];

        reachable[0] = true;
        queue[0] = 0;

        let mut read_idx = 0;
        let mut write_idx = 1;

        while read_idx < write_idx {
            let current = queue[read_idx];
            read_idx += 1;

            for &button in &buttons {
                let mut next = transform(current, button);

                if next > 9999 {
                    next = current;
                }

                if !reachable[next as usize] {
                    reachable[next as usize] = true;
                    queue[write_idx] = next;
                    write_idx += 1;
                }
            }
        }

        let mut sum = 0u32;
        for (num, &reachable) in reachable.iter().enumerate() {
            if reachable { sum += num as u32; }
        }

        Some(sum)
    }
}

pub(crate) fn transform(num: u32, button: Button) -> u32 {
    let mut num = num;
    match button {
        Button::Append(n) => {
            num *= 10;
            num += n as u32;
            num
        }
        Button::Multiply(n) => num * n as u32,
        Button::Divide(n) => num / n as u32,
        Button::Replace { from, to } => replace_digits(num, from, to),
        Button::Octal => to_octal(num),
        Button::Backspace => num / 10,
    }
}

pub(crate) fn to_octal(num: u32) -> u32 {
    if num == 0 { return 0 }

    let mut oct = 0;
    let mut exp = 1;
    let mut dec = num;

    while dec > 0 {
        oct += (dec % 8) * exp;
        dec /= 8;
        exp *= 10;
    }

    oct
}

pub(crate) fn replace_digits(num: u32, old_digit: u8, new_digit: u8) -> u32 {
    let mut num_str = num.to_string();
    let from = old_digit.to_string();
    let to = new_digit.to_string();

    num_str = num_str.replace(&from, &to);

    num_str.parse::<u32>().expect("Failed to parse number string back into u32")
}
