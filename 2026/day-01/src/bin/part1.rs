use std::collections::HashMap;

fn main() {
    let input = include_str!("../../../../advent-of-code-input/2026/day-01.txt");
    let output = part1(input);
    println!("{output}");
}

fn part1(input: &str) -> u64 {
    let mut result = 1;
    let values = input
        .lines()
        .map(|f| f.parse::<u64>().unwrap())
        .collect::<Vec<u64>>();

    let mut counts: HashMap<u64, u64> = HashMap::new();
    for value in values {
        *counts.entry(value).or_insert(0) += 1;
    }
    let mut max_count_pairs = counts.iter().collect::<Vec<(&u64, &u64)>>();
    max_count_pairs.sort_by(|a, b| b.1.cmp(a.1));

    for i in 0..3 {
        let indicator = max_count_pairs[i].0;
        dbg!(indicator);
        result *= indicator;
    }

    result
}

mod test {
    use super::*;
    #[test]
    fn it_works() {
        let input = "57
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
        let output = part1(input);
        assert_eq!(output, 186276);
    }
}
