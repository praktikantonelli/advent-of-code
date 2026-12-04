fn main() {
    let input = include_str!("../../../../advent-of-code-input/2026/day-04.txt");
    let output = part2(input);
    println!("Output: {output}");
}

fn color(c: char) -> u8 {
    match c {
        'r' => 0b1,
        'o' => 0b10,
        'y' => 0b100,
        'g' => 0b1000,
        'b' => 0b10000,
        'v' => 0b100000,
        '?' => 0b111111,
        _ => {
            dbg!(c);
            unreachable!()
        }
    }
}

fn minimal(line: &str) -> usize {
    let colors: Vec<_> = line.chars().map(color).collect();
    (1..=colors.len())
        .find(|&chunk_size| {
            let mut acc = vec![u8::MAX; chunk_size];
            colors.chunks(chunk_size).all(|chunk| {
                acc.iter_mut().zip(chunk).for_each(|(a, b)| *a &= b);
                acc.iter().all(|&v| v != 0)
            })
        })
        .unwrap()
}

pub fn part2(input: &str) -> usize {
    minimal(&input.replace(['\n', '\r'], ""))
}
