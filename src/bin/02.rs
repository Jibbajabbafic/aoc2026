use std::collections::HashMap;

advent_of_code::solution!(2);

fn get_int(c: &char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("not a valid input: {}", c),
    }
}

fn get_dist(current: i64, previous: i64) -> i64 {
    (current - previous - 1).rem_euclid(6) + 1
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut previous = 0;
    let mut result = 0;
    for c in input.trim().chars() {
        let current = get_int(&c);
        result += get_dist(current, previous);
        previous = current;
    }
    Some(result.try_into().unwrap())
}

fn check_max_char_dist(count: &HashMap<char, i64>, c: &char, previous: &mut i64) -> i64 {
    let mut dist = 0;
    if count.contains_key(c) {
        let current = get_int(c);
        dist = get_dist(current, *previous);
        dist += 6 * (count[c] - 1);
        *previous = current;
    }
    dist
}

pub fn part_two(input: &str) -> Option<i64> {
    let mut count: HashMap<char, i64> = HashMap::<char, i64>::new();
    for c in input.trim().chars() {
        *count.entry(c).or_default() += 1;
    }
    let mut previous: i64 = get_int(&'r');
    let mut result: i64 = 0;
    // rvbgyo max dist
    result += check_max_char_dist(&count, &'r', &mut previous);
    result += check_max_char_dist(&count, &'v', &mut previous);
    result += check_max_char_dist(&count, &'b', &mut previous);
    result += check_max_char_dist(&count, &'g', &mut previous);
    result += check_max_char_dist(&count, &'y', &mut previous);
    result += check_max_char_dist(&count, &'o', &mut previous);
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("rybryb");
        assert_eq!(result, Some(32));
    }
}
