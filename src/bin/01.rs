use std::collections::HashMap;

advent_of_code::solution!(1);

fn count_all(input: &str) -> HashMap<i64, i64> {
    let mut map = HashMap::<i64, i64>::new();
    for line in input.trim().lines() {
        let n = line.trim().parse::<i64>().unwrap();
        *map.entry(n).or_default() += 1;
    }
    map
}

pub fn part_one(input: &str) -> Option<i64> {
    let counts = count_all(input);
    let mut result: Vec<(i64, i64)> = counts.into_iter().collect();
    result.sort_by(|a, b| b.1.cmp(&a.1));
    Some(result.iter().take(3).map(|(n, _)| n).product())
}

pub fn part_two(input: &str) -> Option<i64> {
    let counts = count_all(input);
    let mut result: Vec<(i64, i64)> = counts.into_iter().collect();
    result.sort_by(|a, b| a.1.cmp(&b.1));
    Some(result.iter().take(3).map(|(n, _)| n).product())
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
