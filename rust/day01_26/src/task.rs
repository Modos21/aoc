use framework::Solution;
use std::collections::HashMap;
use std::str::FromStr;
use std::string::ParseError;

pub struct Day01;

pub struct Numbers(Vec<u16>);

impl FromStr for Numbers {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut nums: Vec<u16> = vec![];

        for line in s.lines() {
            let num = match line.trim().parse::<u16>() {
                Ok(n) => n,
                Err(_) => panic!("Failed to parse to u16"),
            };

            nums.push(num);
        }

        Ok(Numbers(nums))
    }
}

impl Solution for Day01 {
    type ParsedInput = Numbers;
    type ResultType = u64;

    fn part_one(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let top_3 = top_n_by_count_ordered(&input.0, 3, |&(_, v)| std::cmp::Reverse(v));
        println!("Top 3 are {:?}", top_3);
        Some(top_3.iter().map(|n| *n as u32).product::<u32>().into())
    }

    fn part_two(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let bot_3 = top_n_by_count_ordered(&input.0, 3, |&(_, v)| v);
        println!("Bottom 3 are {:?}", bot_3);
        Some(bot_3.iter().map(|n| *n as u32).product::<u32>().into())
    }
}

fn top_n_by_count_ordered<K, F>(nums: &[u16], n: u16, order: F) -> Vec<u16>
where
    F: FnMut(&(u16, u16)) -> K,
    K: Ord {
    let mut num_counts: HashMap<u16, u16> = HashMap::new();

    for &num in nums {
        *num_counts.entry(num).or_insert(0u16) += 1;
    }

    let mut sorted_nums = num_counts
        .iter()
        .map(|(k, v)| (*k, *v))
        .collect::<Vec<(u16, u16)>>();

    sorted_nums.sort_unstable_by_key(order);

    let top_3 = sorted_nums
        .iter()
        .take(n.into())
        .map(|(k, _)| *k as u16)
        .collect::<Vec<u16>>();

    top_3
}
