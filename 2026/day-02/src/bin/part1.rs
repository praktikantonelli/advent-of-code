fn main() {
    let input = include_str!("../../../../advent-of-code-input/2026/day-02.txt");
    let output = part1(input);
    println!("{output}");
}

#[derive(Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Into<u64> for Color {
    fn into(self) -> u64 {
        match self {
            Self::Red => 1,
            Self::Orange => 2,
            Self::Yellow => 3,
            Self::Green => 4,
            Self::Blue => 5,
            Self::Violet => 6,
        }
    }
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => {
                println!("Invalid char: {value}");
                panic!();
            }
        }
    }
}

struct State {
    color: Color,
}

impl State {
    fn new() -> Self {
        State { color: Color::Red }
    }

    fn find_next(&mut self, next_color: Color) -> u64 {
        let current_color_value: u64 = self.color.into();
        let next_color_value: u64 = next_color.into();
        if current_color_value < next_color_value {
            self.color = next_color;
            next_color_value - current_color_value
        } else if current_color_value == next_color_value {
            6
        } else {
            self.color = next_color;
            6 - (current_color_value - next_color_value)
        }
    }
}

fn part1(input: &str) -> u64 {
    let mut length = 0;
    let mut state = State::new();
    for c in input.chars().filter(|c| !c.is_whitespace()) {
        length += state.find_next(c.into());
    }

    length
}

#[cfg(test)]
mod test {
    use super::part1;
    #[test]
    fn it_works_1() {
        let input = "obbvb";
        let output = part1(input);
        assert_eq!(output, 16);
    }
    #[test]
    fn it_works_2() {
        let input = "roygbv";
        let output = part1(input);
        assert_eq!(output, 11);
    }
    #[test]
    fn it_works_3() {
        let input = "vbgyor";
        let output = part1(input);
        assert_eq!(output, 30);
    }
    #[test]
    fn it_works_4() {
        let input = "vvvvvv";
        let output = part1(input);
        assert_eq!(output, 35);
    }
}
