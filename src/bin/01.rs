// --- Day 1: Dusty Shed ---

use std::{cmp::Reverse, collections::HashMap};

use rayon::{iter::ParallelIterator, str::ParallelString};

advent_of_code::solution!(1);

struct IdFrequencies {
    entries: Vec<(u64, u64)>,
}

impl IdFrequencies {
    fn new(input: &str) -> Self {
        let frequencies = input
            .par_lines()
            .filter_map(|line| line.parse::<u64>().ok())
            .fold(HashMap::<u64, u64>::new, |mut acc, id| {
                *acc.entry(id).or_default() += 1;
                acc
            })
            .reduce(HashMap::new, |mut acc, map| {
                for (id, count) in map {
                    *acc.entry(id).or_default() += count;
                }
                acc
            });

        Self {
            entries: frequencies.into_iter().collect(),
        }
    }

    fn sort_by_frequency_descending(mut self) -> Self {
        self.entries
            .sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
        self
    }

    fn sort_by_frequency_ascending(mut self) -> Self {
        self.entries.sort_unstable_by_key(|&(id, count)| (count, id));
        self
    }

    fn take(mut self, n: usize) -> Self {
        self.entries.truncate(n);
        self
    }

    fn product_of_ids(&self) -> u64 {
        self.entries.iter().map(|&(id, _)| id).product()
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        IdFrequencies::new(input)
            .sort_by_frequency_descending()
            .take(3)
            .product_of_ids(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(
        IdFrequencies::new(input)
            .sort_by_frequency_ascending()
            .take(3)
            .product_of_ids(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
