use itertools::Itertools;

#[aoc_generator(day1)]
pub fn input_generator(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|str| str.parse::<usize>().unwrap())
        .collect()
}

#[aoc(day1, part1)]
pub fn solve_part1(ids: &Vec<usize>) -> usize {
    let counts = ids.into_iter().counts();

    let mut top_3 = [(0, 0); 3];

    for (&num, &count) in &counts {
        if count > top_3[0].1 {
            top_3[2] = top_3[1];
            top_3[1] = top_3[0];
            top_3[0] = (*num, count);
        } else if count > top_3[1].1 {
            top_3[2] = top_3[1];
            top_3[1] = (*num, count);
        } else if count > top_3[2].1 {
            top_3[2] = (*num, count);
        }
    }

    top_3
        .iter()
        .map(|(key, _)| key)
        .product()
}

#[aoc(day1, part2)]
pub fn solve_part2(ids: &Vec<usize>) -> usize {
    let counts = ids.into_iter().counts();

    let mut bottom_3 = [(usize::MAX, usize::MAX); 3];

    for (&num, &count) in &counts {
        if count < bottom_3[0].1 {
            bottom_3[2] = bottom_3[1];
            bottom_3[1] = bottom_3[0];
            bottom_3[0] = (*num, count);
        } else if count < bottom_3[1].1 {
            bottom_3[2] = bottom_3[1];
            bottom_3[1] = (*num, count);
        } else if count < bottom_3[2].1 {
            bottom_3[2] = (*num, count);
        }
    }

    bottom_3
        .iter()
        .map(|(key, _)| key)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST1: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_test() {
        assert_eq!(solve_part1(&input_generator(TEST1)), 186276);
    }

    #[test]
    fn part2_test() {
        assert_eq!(solve_part2(&input_generator(TEST1)), 193050);
    }
}