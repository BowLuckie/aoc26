use aoc::get_input_file;

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

type Barcode = Vec<Option<Color>>;

fn barcode(s: &str) -> Barcode {
    use Color::*;
    let mut buf = Vec::with_capacity(s.len());
    for c in s.chars() {
        let color = match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            '?' => {
                buf.push(None);
                continue;
            }
            _ => panic!("skill issue detected"),
        };
        buf.push(Some(color));
    }
    buf
}

fn main() {
    let input = get_input_file("d04");

    let part1 = input
        .lines()
        .map(str::trim)
        .map(barcode)
        .map(solve)
        .sum::<usize>();
    println!("part 1: {part1}");

    let part2 = solve(barcode(&input.lines().collect::<String>()));
    println!("part 2: {part2}");
}

fn solve(barcode: Vec<Option<Color>>) -> usize {
    for i in 1..barcode.len() + 1 {
        if let Some(solution) = check_n(i, &barcode) {
            return solution.len();
        }
    }

    panic!("skill issue detected")
}

fn check_n(n: usize, barcode: &[Option<Color>]) -> Option<Vec<Color>> {
    let mut buf = Vec::new();
    for i in 0..n {
        let en = barcode[i..].iter().step_by(n).collect::<Vec<_>>();
        buf.push(unify(&en));
    }

    buf.into_iter().collect()
}

fn unify(the_thing: &[&Option<Color>]) -> Option<Color> {
    let mut pattern = None;

    for color in the_thing.iter().filter_map(|c| c.as_ref()) {
        match pattern {
            Some(p) if p != *color => return None,
            None => pattern = Some(*color),
            _ => {}
        }
    }

    Some(pattern.unwrap_or(Color::Red))
}
