use aoc::get_input_file;
use glam::IVec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForestItem {
    Tree,
    NoTree,
}

impl TryFrom<char> for ForestItem {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        let occupied = match c {
            '#' => ForestItem::Tree,
            '.' => ForestItem::NoTree,
            _ => return Err(format!("{c} is not a forest item")),
        };

        Ok(occupied)
    }
}

pub type Forest = Vec<ForestItem>;

fn main() {
    let s = get_input_file("d03");
    let mut lines = s.lines();

    let height = lines.clone().count();
    let width = lines.next().unwrap().len();

    let forest: Forest = s
        .chars()
        .filter(|c| matches!(c, '#' | '.'))
        .map(|c| c.try_into().unwrap())
        .collect();

    assert_eq!(forest.len(), width * height);

    let rows: Vec<&[ForestItem]> = forest.chunks(width).collect();

    println!(
        "part1: {}\n\
        part2: {}",
        part1(rows.clone()),
        part2(rows)
    );
}

#[allow(unused)]
fn part1(rows: Vec<&[ForestItem]>) -> usize {
    let mut squares_found = 0;
    for (rown, row) in rows.iter().enumerate() {
        for (this, t) in row.iter().enumerate() {
            if t == &ForestItem::NoTree {
                continue;
            }
            for (offset, o) in (row[this + 1..]).iter().enumerate() {
                if o == &ForestItem::NoTree {
                    continue;
                }

                let other = this + offset + 1;

                let distance = offset + 1;

                let Some(down_row) = rows.get(distance + rown) else {
                    continue;
                };

                let down_this = down_row[this];
                let down_other = down_row[other];

                if let (ForestItem::Tree, ForestItem::Tree) = (down_this, down_other) {
                    squares_found += 1;
                }
            }
        }
    }

    squares_found
}

fn part2(rows: Vec<&[ForestItem]>) -> usize {
    let mut squares_found = 0;

    for (y1, row1) in rows.iter().enumerate() {
        for (x1, _a) in row1.iter().enumerate() {
            for (y2, row2) in rows.iter().enumerate() {
                for (x2, _b) in row2.iter().enumerate() {
                    let (p1, p2) = ((x1 as i32, y1 as i32).into(), (x2 as i32, y2 as i32).into());

                    if p1 == p2 {
                        continue;
                    }

                    let (found, p3, p4) = check_square(&rows, p1, p2);

                    if found {
                        println!("{} {} {} {}", p1, p2, p3, p4);
                        squares_found += 1;
                    }
                }
            }
        }
    }

    squares_found / 4
}

fn check_square(rows: &Vec<&[ForestItem]>, p1: IVec2, p2: IVec2) -> (bool, IVec2, IVec2) {
    if !matches!(
        (tree_from_cord(rows, p1), tree_from_cord(rows, p2)),
        (ForestItem::Tree, ForestItem::Tree),
    ) {
        return (false, p1, p2);
    }

    let d = p2 - p1;
    let d90 = d.rotate([0, -1].into());
    let p3 = p1 + d90;
    let p4 = p3 + d;
    (
        matches!(
            (tree_from_cord(rows, p3), tree_from_cord(rows, p4)),
            (ForestItem::Tree, ForestItem::Tree),
        ),
        p3,
        p4,
    )
}

fn tree_from_cord(rows: &Vec<&[ForestItem]>, p: IVec2) -> ForestItem {
    let Some(target_row) = rows.get(p.x as usize) else {
        return ForestItem::NoTree;
    };

    let Some(target) = target_row.get(p.y as usize) else {
        return ForestItem::NoTree;
    };

    *target
}
