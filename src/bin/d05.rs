use std::{
    collections::{HashMap, HashSet},
    fmt::{self, Display, Formatter},
    str::Chars,
};

use aoc::get_input_file;

use crate::Instruction::{Push, Transform};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Instruction {
    Oct,
    Bksp,
    Push(usize),
    Mult(usize),
    Div(usize),
    Transform(usize, usize),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s = match self {
            Instruction::Oct => "[oct]".into(),
            Instruction::Bksp => "[bksp]".into(),
            Push(n) => format!("[{n}]"),
            Instruction::Mult(n) => format!("[*{n}]"),
            Instruction::Div(n) => format!("[/{n}]"),
            Transform(from, to) => format!("[{from}->{to}]"),
        };

        write!(f, "{}", s)?;

        Ok(())
    }
}

fn consume_instruction(s: &str) -> Instruction {
    let mut chars = s.chars();
    assert_eq!(chars.next(), Some('['));

    match chars.next().expect("skill issue detected") {
        a @ '0'..='9' => push_or_transform(&mut chars, a.to_digit(10).unwrap() as usize),
        '*' => Instruction::Mult(consume_literal(&mut chars)),
        '/' => Instruction::Div(consume_literal(&mut chars)),
        'o' => Instruction::Oct,
        'b' => Instruction::Bksp,
        _ => panic!("{:?}", chars),
    }
}

fn consume_literal(chars: &mut Chars<'_>) -> usize {
    chars.next().unwrap().to_digit(10).unwrap() as usize
}

fn push_or_transform(chars: &mut Chars<'_>, primrary: usize) -> Instruction {
    match chars.next().expect("skill issue detected") {
        ']' => Push(primrary),
        '-' => {
            assert_eq!(chars.next(), Some('>'));
            Transform(
                primrary,
                chars.next().unwrap().to_digit(10).unwrap() as usize,
            )
        }
        _ => panic!("skill issue"),
    }
}

fn main() {
    let instructions = get_input_file("d05")
        .split(" ")
        .map(consume_instruction)
        .collect::<Vec<Instruction>>();

    println!(
        "part1: {}\n\
        part2: {}",
        part1(instructions.clone()),
        part2(instructions)
    );
}

fn part1(instructions: Vec<Instruction>) -> usize {
    let mut map = HashMap::new();
    for n in 1..=3 {
        let cart = cart_product(&instructions, n);

        for iset in cart {
            map.insert(parse(&iset), iset);
        }
    }

    let mut keys = map.keys().copied().collect::<Vec<usize>>();
    keys.sort();

    // for key in &keys {
    //     print!("{}: ", key);
    //     for item in map[key].clone() {
    //         print!("{}", item)
    //     }
    //     println!()
    // }

    keys.iter().sum()
}

fn part2(instructions: Vec<Instruction>) -> usize {
    let mut set: HashSet<usize> = HashSet::new();
    let mut visited: HashSet<Vec<usize>> = HashSet::new();

    walk(vec![0], &instructions, &mut set, &mut visited);

    set.iter().sum()
}

fn walk(
    node: Vec<usize>,
    instructions: &[Instruction],
    numbers: &mut HashSet<usize>,
    visited: &mut HashSet<Vec<usize>>,
) {
    if !visited.insert(node.clone()) {
        return;
    }

    numbers.insert(stack_to_number(&node));

    for inst in instructions {
        let mut next = node.clone();

        if apply_inst(*inst, &mut next) {
            walk(next, instructions, numbers, visited);
        }
    }
}

fn parse(instructions: &[Instruction]) -> usize {
    let mut stack: Vec<usize> = vec![0];
    for inst in instructions {
        apply_inst(*inst, &mut stack);
    }

    stack.iter().fold(0, |acc, &n| acc * 10 + n)
}

fn apply_inst(instruction: Instruction, stack: &mut Vec<usize>) -> bool {
    let old = stack.clone();
    match &instruction {
        Instruction::Bksp => {
            if stack.len() > 1 {
                stack.pop();
            } else {
                *stack = vec![0];
            }
        }
        Instruction::Oct => {
            let number = stack_to_number(stack);
            let oct: Vec<usize> = number_to_stack(number, 8);
            *stack = oct;
        }
        Push(n) => {
            if *stack == [0] {
                stack[0] = *n
            } else {
                stack.push(*n);
            }
        }
        Instruction::Mult(n) => {
            let number = stack_to_number(stack);
            *stack = number_to_stack(number * *n, 10);
        }
        Instruction::Div(n) => {
            let number = stack_to_number(stack);
            *stack = number_to_stack(number / *n, 10);
        }
        Transform(from, to) => {
            let mut new_stack = Vec::new();
            for n in &*stack {
                if *n == *from {
                    new_stack.push(*to);
                } else {
                    new_stack.push(*n);
                }
            }
            *stack = new_stack
        }
    };

    if stack.len() > 4 {
        *stack = old;
        return false;
    }

    true
}

fn number_to_stack(mut number: usize, radix: usize) -> Vec<usize> {
    if number == 0 {
        return vec![0];
    }

    let mut stack = Vec::new();

    while number > 0 {
        stack.push(number % radix);
        number /= radix;
    }

    stack.reverse();
    stack
}

fn stack_to_number(stack: &[usize]) -> usize {
    stack.iter().fold(0, |acc, &n| acc * 10 + n)
}

fn cart_product<T: Copy>(list: &[T], n: usize) -> Vec<Vec<T>> {
    if n == 0 {
        return vec![vec![]];
    }

    let smaller = cart_product(list, n - 1);

    smaller
        .iter()
        .flat_map(|prefix| {
            list.iter().map(|item| {
                let mut combination = prefix.clone();
                combination.push(*item);
                combination
            })
        })
        .collect()
}
