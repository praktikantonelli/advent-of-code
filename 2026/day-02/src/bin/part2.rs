fn main() {
    let input = include_str!("../../../../advent-of-code-input/2026/day-02.txt");
    let output = part2(input);
    println!("{output}");
}

fn parse(input: &str) -> Vec<usize> {
    input.trim().bytes().map(to_index).collect()
}

fn part2(input: &str) -> u32 {
    let input = parse(input);
    let mut frequency = [0; 6];
    input.iter().for_each(|&index| frequency[index] += 1);

    let mut distance = 0;
    let mut next = 6;

    for index in b"rvbgyo".map(to_index) {
        if frequency[index] > 0 {
            distance += next + 6 * (frequency[index] - 1);
            next = 5;
        } else {
            next -= 1;
        }
    }

    distance
}

fn to_index(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn distance(from: usize, to: usize) -> usize {
    if to > from {
        to - from
    } else {
        6 - to + from
    }
}

#[cfg(test)]
mod test {
    use super::part2;

    #[test]
    fn it_works1() {
        let input = "rybryb";
        let output = part2(input);
        assert_eq!(output, 32);
    }
    #[test]
    fn it_works2() {
        let input = "vrvbvg";
        let output = part2(input);
        assert_eq!(output, 33);
    }
    #[test]
    fn it_works3() {
        let input = "groovyyoyo";
        let output = part2(input);
        assert_eq!(output, 55);
    }
    #[test]
    fn it_works4() {
        let input = "roygbvroygbvroygbv";
        let output = part2(input);
        assert_eq!(output, 103);
    }
}
