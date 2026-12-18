// Waypoints appear in a repeating pattern of 'roygbv', so this sounds like a clear case of % 6 or some type of encoding

#[aoc_generator(day2)]
pub fn input_generator(input: &str) -> Vec<usize> {
    input
        .chars()
        .map(|ch| match ch {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _   => unreachable!()
        })
        .collect()
}

#[aoc(day2, part1)]
pub fn solve_part1(insts: &Vec<usize>) -> usize {
    let mut pos = 0;
    let mut dist = 0;

    for &inst in insts {
        if inst > pos {
            dist += inst - pos;
        } else if inst == pos {
            dist += 6;
        } else {
            dist += 6 - pos + inst;
        }

        pos = inst;
    }
    
    dist
}

#[aoc(day2, part2)]
pub fn solve_part2(insts: &Vec<usize>) -> usize {
    let mut count = [0; 6];

    for &inst in insts {
        count[inst] += 1;
    }

    let mut dist = count[0] * 6;
    let mut skip = 1;

    for idx in (1..=5).rev() {
        if count[idx] > 0 {
            dist += count[idx] * 6 - skip;
            skip = 1;
        } else {
            skip += 1;
        }
    }
    
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST1: &str = "obbvb";
    const TEST2: &str = "roygbv";
    const TEST3: &str = "vbgyor";
    const TEST4: &str = "vvvvvv";
    const TEST5: &str = "rybryb"; // rrbbyy
    const TEST6: &str = "vrvbvg"; // rvvvbg
    const TEST7: &str = "groovyyoyo"; 
    const TEST8: &str = "roygbvroygbvroygbv"; 

    #[test]
    fn part1_test1() {
        assert_eq!(solve_part1(&input_generator(TEST1)), 16);
    }

    #[test]
    fn part1_test2() {
        assert_eq!(solve_part1(&input_generator(TEST2)), 11);
    }

    #[test]
    fn part1_test3() {
        assert_eq!(solve_part1(&input_generator(TEST3)), 30);
    }

    #[test]
    fn part1_test4() {
        assert_eq!(solve_part1(&input_generator(TEST4)), 35);
    }

    #[test]
    fn part2_test5() {
        assert_eq!(solve_part2(&input_generator(TEST5)), 32);
    }

    #[test]
    fn part2_test6() {
        assert_eq!(solve_part2(&input_generator(TEST6)), 33);
    }

    #[test]
    fn part2_test7() {
        assert_eq!(solve_part2(&input_generator(TEST7)), 55);
    }

    #[test]
    fn part2_test8() {
        assert_eq!(solve_part2(&input_generator(TEST8)), 103);
    }
}