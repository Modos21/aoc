use framework::Solution;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::str::FromStr;

#[allow(unused)]
pub(crate) struct Day06;

#[allow(unused)]
#[derive(Debug)]
pub(crate) struct Connections(HashMap<u16, HashSet<u16>>);

#[allow(unused)]
pub(crate) struct Connection {
    pub num: u16,
    pub neighbors: Vec<u16>,
}

impl FromStr for Connections {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut conns = HashMap::new();

        for line in s.lines() {
            let conn_strs = line.split("-").collect::<Vec<_>>();
            let num = u16::from_str(conn_strs[0]).expect("Failed to parse number to u16");
            let neighbor_strs = conn_strs[1].split(",").collect::<Vec<_>>();

            for neighbor in neighbor_strs {
                let id = u16::from_str(neighbor).expect("Failed to parse number to u16");
                conns.entry(id).or_insert(HashSet::new()).insert(num);
                conns.entry(num).or_insert(HashSet::new()).insert(id);
            }
        }

        Ok(Connections(conns))
    }
}

impl Solution for Day06 {
    type ParsedInput = Connections;
    type ResultType = u16;

    fn part_one(input: Self::ParsedInput) -> Option<Self::ResultType> {
        // create the grid based on the ID count
        let grid_sidelen = input.0.len().isqrt();
        let mid_idx = (grid_sidelen - 1) / 2;
        let mut grid = vec![vec![0u16; grid_sidelen]; grid_sidelen];
        let mut visited = vec![];

        // place the starting corner at [0, 0] and iterate until [mid_idx, mid_idx]
        // filling every index based on the known connections and neighbor counts
        // IDs with 3 neighbors must be on the edges of the grid
        for y in 0..=mid_idx {
            for x in 0..=mid_idx {
                let n_count_needed = match (x, y) {
                    (0, 0) => 2,
                    (0, _) | (_, 0) => 3,
                    _ => 4,
                };

                // check what indices our next cell has as its known neighbors
                // (since the algorithm works down and right, all cells up and
                // left from the current pos must be known)
                let from_n_idxs = match (x, y) {
                    (0, 0) => vec![],
                    (0, _) => vec![(0, y - 1)],
                    (_, 0) => vec![(x - 1, 0)],
                    _ => vec![(x, y - 1), (x - 1, y)],
                };

                let mut from_ns = vec![];
                for offset in from_n_idxs {
                    from_ns.push(grid[offset.0][offset.1]);
                }

                //println!("Checking ({x}, {y}) for {n_count_needed} conns with neighbors {from_ns:?}");

                if let Some(next) = find_id_with(&input, n_count_needed, &from_ns, &visited) {
                    grid[x][y] = next;
                    visited.push(next);
                    //println!("Setting {next:4} to [{x}, {y}]");
                } else {
                    panic!(
                        "No ID fitting the criteria for pos ({x}, {y}) found; ({n_count_needed}) {from_ns:?}"
                    );
                }
            }
        }

        Some(grid[mid_idx][mid_idx])
    }

    fn part_two(_input: Self::ParsedInput) -> Option<Self::ResultType> {
        //TODO
        None
    }
}

#[allow(unused)]
pub(crate) fn find_id_with(
    conns: &Connections,
    conn_count: u16,
    neighbors: &[u16],
    skip: &[u16],
) -> Option<u16> {
    let conns = &conns.0;
    if let Some((id, _)) = conns.iter().find(|&kv| {
        !skip.contains(kv.0) && kv.1.len() == conn_count as usize && contains_all(kv.1, neighbors)
    }) {
        Some(*id)
    } else {
        None
    }
}

#[allow(unused)]
pub(crate) fn contains_all<T>(set: &HashSet<T>, values: &[T]) -> bool
where
    T: PartialEq + Eq + Hash,
{
    values.iter().all(|n| set.contains(n))
}
