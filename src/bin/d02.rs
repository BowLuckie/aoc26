use aoc::get_input_file;
use std::collections::HashMap;

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use crate::Color::{Blue, Green, Orange, Red, Violet, Yellow};

        let color = match value {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,

            _ => return Err(format!("invalid color input {}", value)),
        };

        Ok(color)
    }
}

impl Color {
    fn next(&self) -> Color {
        match self {
            Color::Red => Color::Orange,
            Color::Orange => Color::Yellow,
            Color::Yellow => Color::Green,
            Color::Green => Color::Blue,
            Color::Blue => Color::Violet,
            Color::Violet => Color::Red,
        }
    }

    fn score(&self, current_color: Color) -> usize {
        let mut c = current_color;
        let mut score = 0;
        if self == &c {
            return 6;
        }
        while self != &c {
            score += 1;
            c = c.next();
        }

        score
    }
}

#[derive(Debug)]
struct Robot {
    distance: usize,
    current_color: Color,
}

impl Robot {
    #[allow(unused)]
    fn seek_to_color(&mut self, target: Color) {
        if self.current_color == target {
            self.distance += 6;
            return;
        }
        while self.current_color != target {
            self.distance += 1;
            self.current_color = self.current_color.next();
        }
    }

    fn seek_next_best(&mut self, cols: &mut HashMap<Color, usize>) {
        let mut keys: Vec<&Color> = cols.keys().collect();

        keys.sort_unstable_by(|l, r| {
            let left_score = l.score(self.current_color);
            let right_score = r.score(self.current_color);

            right_score.cmp(&left_score)
        });

        let next_best = *keys[0];
        self.distance += next_best.score(self.current_color);
        self.current_color = next_best;

        *cols.entry(next_best).or_insert(1) -= 1;

        if cols[&next_best] == 0 {
            cols.remove(&next_best);
        }
    }
}

fn main() {
    let mut cols = get_input_file("d02")
        .chars()
        .filter(|c| c.is_ascii_lowercase())
        .map(|c| c.try_into())
        .collect::<Result<Vec<Color>, _>>()
        .unwrap()
        .iter()
        .fold(HashMap::<Color, usize>::new(), |mut map, color| {
            *map.entry(*color).or_insert(0) += 1;
            map
        });

    println!("{:?}", cols);

    let mut robot = Robot {
        distance: 0,
        current_color: Color::Red,
    };

    while !cols.is_empty() {
        robot.seek_next_best(&mut cols);
    }

    println!("{:?}", robot)
}
