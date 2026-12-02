// --- Day 2: Fulminating Farmland ---

advent_of_code::solution!(2);

const LENGTH: u64 = 6;
const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const LONGEST_DISTANCES_ORDER: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn get_position(ordering: &[char; 6], character: char) -> Option<u64> {
    ordering
        .iter()
        .position(|&c| c == character)
        .map(|index| index as u64)
}

fn get_distance(first: char, second: char) -> Option<u64> {
    let first_index: u64 = get_position(&ORDER, first)?;
    let second_index: u64 = get_position(&ORDER, second)?;

    if first_index >= second_index {
        Some(second_index + LENGTH - first_index)
    } else {
        Some(second_index - first_index)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let first_line = input.lines().next()?;

    let with_starting_r = 'r'.to_string() + first_line;

    with_starting_r
        .chars()
        .collect::<Vec<char>>()
        .windows(2)
        .map(|window| get_distance(window[0], window[1]))
        .sum()
}

pub fn part_two(input: &str) -> Option<u64> {
    let first_line = input.lines().next()?;

    let with_starting_r = 'r'.to_string() + first_line;

    let mut sorted_chars = with_starting_r.chars().collect::<Vec<char>>();

    sorted_chars.sort_by(|a, b| {
        let a_index = get_position(&LONGEST_DISTANCES_ORDER, *a).unwrap();
        let b_index = get_position(&LONGEST_DISTANCES_ORDER, *b).unwrap();
        a_index.cmp(&b_index)
    });

    sorted_chars
        .windows(2)
        .map(|window| get_distance(window[0], window[1]))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    // If a day has multiple example inputs, you can use the `read_file_part()` helper in your tests instead of `read_file()`. If this e.g. applies to day 1, you can create a second example file `01-2.txt` and invoke the helper like `let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 2));`. This supports an arbitrary number of example files.

    #[test]
    fn test_part_one_1() {
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_one_2() {
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_one_3() {
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_one_4() {
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two_5() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_6() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(33));
    }

    #[test]
    fn test_part_two_7() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_8() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(103));
    }
}
