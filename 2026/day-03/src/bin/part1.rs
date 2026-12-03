use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Sub, SubAssign};
fn main() {
    let input = include_str!("../../../../advent-of-code-input/2026/day-03.txt");
    let output = part1(input);
    println!("{output}");
}

fn part1(input: &str) -> u32 {
    let input = parse(input);
    input.0
}

type Input = (u32, u32);

pub fn parse(input: &str) -> Input {
    let grid = Grid::parse(input);
    let tree = |point| grid.contains(point) && grid[point] == b'#';
    let trees: Vec<_> = grid.points().filter(|&point| grid[point] == b'#').collect();

    let mut part_one = 0;
    let mut part_two = 0;

    for (i, &first) in trees.iter().enumerate() {
        for &second in &trees[i + 1..] {
            if first.x < second.x {
                let orthogonal = (second - first).clockwise();
                let square = tree(first + orthogonal) && tree(second + orthogonal);

                part_one += u32::from(square && first.y == second.y);
                part_two += u32::from(square);
            }
        }
    }

    (part_one, part_two)
}
pub const ORIGIN: Point = Point::new(0, 0);
pub const UP: Point = Point::new(0, -1);
pub const DOWN: Point = Point::new(0, 1);
pub const LEFT: Point = Point::new(-1, 0);
pub const RIGHT: Point = Point::new(1, 0);
pub const ORTHOGONAL: [Point; 4] = [UP, DOWN, LEFT, RIGHT];
// Left to right and top to bottom.
pub const DIAGONAL: [Point; 8] = [
    Point::new(-1, -1),
    UP,
    Point::new(1, -1),
    LEFT,
    RIGHT,
    Point::new(-1, 1),
    DOWN,
    Point::new(1, 1),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    #[inline]
    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    #[inline]
    #[must_use]
    pub fn clockwise(self) -> Self {
        Self::new(-self.y, self.x)
    }

    #[inline]
    #[must_use]
    pub fn counter_clockwise(self) -> Self {
        Self::new(self.y, -self.x)
    }

    #[inline]
    #[must_use]
    pub fn manhattan(self, other: Self) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

impl From<u8> for Point {
    #[inline]
    fn from(value: u8) -> Self {
        match value {
            b'^' | b'U' => UP,
            b'v' | b'D' => DOWN,
            b'<' | b'L' => LEFT,
            b'>' | b'R' => RIGHT,
            _ => unreachable!(),
        }
    }
}

impl Hash for Point {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(self.x as u32);
        state.write_u32(self.y as u32);
    }
}

impl Add for Point {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Point {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Mul<i32> for Point {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: i32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl Sub for Point {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Point {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}
#[derive(Clone, Eq, PartialEq)]
pub struct Grid<T> {
    pub width: i32,
    pub height: i32,
    pub bytes: Vec<T>,
}

impl Grid<u8> {
    #[must_use]
    pub fn parse(input: &str) -> Self {
        let raw: Vec<_> = input.lines().map(str::as_bytes).collect();

        let width = raw[0].len() as i32;
        let height = raw.len() as i32;
        let bytes = raw.concat();

        Self {
            width,
            height,
            bytes,
        }
    }

    #[must_use]
    pub fn parse_with_border(input: &str) -> Self {
        // Size things large enough so that both orthogonal and diagonal access hits a newline.
        // This shifts 0,0 to 1,1. Non-newline iteration would be `1..height-1` and `1..width`,
        // although it is still often faster to iterate `0..height` and `0..width` when visiting
        // newline is harmless. For convenience, the allocation is oversized to compensate for unit
        // tests that omit a trailing newline.
        let width = input.lines().next().unwrap().len() + 1;
        let height = input.len().div_ceil(width) + 2;
        let size = width * height + 1;
        let mut bytes = Vec::with_capacity(size);

        bytes.resize(width + 1, b'\n');
        bytes.extend_from_slice(input.as_bytes());
        bytes.resize(size, b'\n');

        Self {
            width: width as i32,
            height: height as i32,
            bytes,
        }
    }

    pub fn print(&self) {
        for row in self.bytes.chunks(self.width as usize) {
            println!("{}", str::from_utf8(row).unwrap());
        }
    }
}

impl<T: Copy + PartialEq> Grid<T> {
    #[must_use]
    pub fn find(&self, needle: T) -> Option<Point> {
        self.bytes
            .iter()
            .position(|&h| h == needle)
            .map(|index| Point::new(index as i32 % self.width, index as i32 / self.width))
    }
}

impl<T: Copy> Grid<T> {
    #[must_use]
    pub fn new(width: i32, height: i32, value: T) -> Self {
        Self {
            width,
            height,
            bytes: vec![value; (width * height) as usize],
        }
    }

    #[must_use]
    pub fn same_size_with<U: Copy>(&self, value: U) -> Grid<U> {
        Grid::new(self.width, self.height, value)
    }
}

impl<T> Grid<T> {
    #[inline]
    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        0 <= point.x && point.x < self.width && 0 <= point.y && point.y < self.height
    }

    #[inline]
    #[must_use = "Iterators are lazy and do nothing unless consumed"]
    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let (width, height) = (self.width, self.height);
        (0..height).flat_map(move |y| (0..width).map(move |x| Point::new(x, y)))
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, index: Point) -> &Self::Output {
        &self.bytes[(self.width * index.y + index.x) as usize]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.bytes[(self.width * index.y + index.x) as usize]
    }
}
#[cfg(test)]
mod test {
    use super::part1;
    #[test]
    fn it_works_1() {
        let input = "#...#
.....
.....
.....
#...#
";
        let output = part1(input);
        assert_eq!(output, 1);
    }
    #[test]
    fn it_works_2() {
        let input = ".#..#
.....
.....
.#..#
.....
";
        let output = part1(input);
        assert_eq!(output, 1);
    }
    #[test]
    fn it_works_3() {
        let input = ".....
.....
.##..
.##..
.....
";
        let output = part1(input);
        assert_eq!(output, 1);
    }
    #[test]
    fn it_works_4() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#
";
        let output = part1(input);
        assert_eq!(output, 1);
    }

    #[test]
    fn it_works_5() {
        let input = "#..#
.##.
.##.
#..#
";
        let output = part1(input);
        assert_eq!(output, 2);
    }

    #[test]
    fn it_works_6() {
        let input = "#...#
.....
..#.#
.....
#.#.#
";
        let output = part1(input);
        assert_eq!(output, 2);
    }

    #[test]
    fn it_works_7() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        let output = part1(input);
        assert_eq!(output, 2);
    }

    #[test]
    fn it_works_8() {
        let input = ".##..
.##.#
.....
#.##.
..##.
";
        let output = part1(input);
        assert_eq!(output, 2);
    }

    #[test]
    fn it_works_9() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#
";
        let output = part1(input);
        assert_eq!(output, 5);
    }

    #[test]
    fn it_works_10() {
        let input = "#####
#####
#####
#####
#####
";
        let output = part1(input);
        assert_eq!(output, 30);
    }
}
