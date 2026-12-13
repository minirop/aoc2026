#![allow(unused)]
use itertools::Itertools;
use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
};

fn main() -> anyhow::Result<()> {
    day11()?;

    Ok(())
}

enum Operand {
    Acc,
    Int(i64),
}

enum Inequality {
    Greater(i64),
    Lower(i64),
}

enum Day11Operation {
    Add(Operand, Operand, Option<Inequality>),
    Sub(Operand, Operand, Option<Inequality>),
}

fn day11() -> anyhow::Result<()> {
    let content = std::fs::read_to_string("day11.txt").unwrap();

    let regex =
        Regex::new("acc = (-?[0-9]+|acc) (\\+|\\-) (-?[0-9]+|acc)( if acc ([<>]) (-?[0-9]+))?")
            .unwrap();

    let mut operations = vec![];
    for line in content.split("\n") {
        if let Some(caps) = regex.captures(line) {
            let left = match &caps[1] {
                "acc" => Operand::Acc,
                val => Operand::Int(val.parse::<i64>()?),
            };
            let right = match &caps[3] {
                "acc" => Operand::Acc,
                val => Operand::Int(val.parse::<i64>()?),
            };

            let condition = if caps.get(4).is_none() {
                None
            } else {
                let operand = caps[6].parse::<i64>()?;
                Some(match &caps[5] {
                    "<" => Inequality::Lower(operand),
                    ">" => Inequality::Greater(operand),
                    _ => unreachable!(),
                })
            };

            let action = match &caps[2] {
                "+" => Day11Operation::Add(left, right, condition),
                "-" => Day11Operation::Sub(left, right, condition),
                _ => unreachable!(),
            };
            operations.push(action);
        }
    }

    let part1 = false;
    if part1 {
        for mut acc in vec![413] {
            //let mut acc = 481i64;

            for action in &operations {
                acc = match action {
                    Day11Operation::Add(left, right, inequality) => {
                        let exec = if let Some(sign) = inequality {
                            match sign {
                                Inequality::Greater(x) => acc > *x,
                                Inequality::Lower(x) => acc < *x,
                            }
                        } else {
                            true
                        };

                        if exec {
                            let left = match left {
                                Operand::Acc => acc,
                                Operand::Int(i) => *i,
                            };

                            let right = match right {
                                Operand::Acc => acc,
                                Operand::Int(i) => *i,
                            };
                            left + right
                        } else {
                            acc
                        }
                    }
                    Day11Operation::Sub(left, right, inequality) => {
                        let exec = if let Some(sign) = inequality {
                            match sign {
                                Inequality::Greater(x) => acc > *x,
                                Inequality::Lower(x) => acc < *x,
                            }
                        } else {
                            true
                        };

                        if exec {
                            let left = match left {
                                Operand::Acc => acc,
                                Operand::Int(i) => *i,
                            };

                            let right = match right {
                                Operand::Acc => acc,
                                Operand::Int(i) => *i,
                            };
                            left - right
                        } else {
                            acc
                        }
                    }
                };
            }

            println!("{acc}");
        }
    } else {
        let mut values = HashSet::from([2026i64]);

        for action in operations.iter().rev() {
            let mut new_values = HashSet::new();
            for current in &values {
                let (prev_value, inequality) = match action {
                    Day11Operation::Add(left, right, inequality) => {
                        let i = match left {
                            // acc = acc + i
                            Operand::Acc => {
                                let Operand::Int(i) = right else {
                                    unreachable!()
                                };

                                i
                            }
                            // acc = i + acc
                            Operand::Int(i) => i,
                        };

                        let prev_value = current - i;
                        (prev_value, inequality)
                    }
                    Day11Operation::Sub(left, right, inequality) => match left {
                        // acc = acc - i
                        Operand::Acc => {
                            let Operand::Int(i) = right else {
                                unreachable!()
                            };

                            let prev_value = current + i;
                            (prev_value, inequality)
                        }
                        // acc = i - acc
                        Operand::Int(i) => {
                            let prev_value = i - current;
                            (prev_value, inequality)
                        }
                    },
                };

                if let Some(condition) = inequality {
                    let exec = match condition {
                        Inequality::Greater(x) => prev_value > *x,
                        Inequality::Lower(x) => prev_value < *x,
                    };
                    if exec {
                        new_values.insert(prev_value);
                    }
                    let no_touch = match condition {
                        Inequality::Greater(x) => current <= x,
                        Inequality::Lower(x) => current >= x,
                    };
                    if no_touch {
                        new_values.insert(*current);
                    }
                } else {
                    new_values.insert(prev_value);
                };
            }

            values = new_values;
        }

        println!("{} values", values.len());
        println!("{values:?}");
    }

    Ok(())
}

fn day10() -> anyhow::Result<()> {
    let content = std::fs::read_to_string("day10.txt").unwrap();

    Ok(())
}

const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const TOP: u8 = 4;
const BOTTOM: u8 = 8;
fn day09() -> anyhow::Result<()> {
    let content = std::fs::read_to_string("day09.txt").unwrap();

    let mut grid = content
        .split("\n")
        .map(|l| l.bytes().collect::<Vec<_>>())
        .filter(|v| v.len() != 0)
        .collect::<Vec<_>>();

    loop {
        let mut modified = false;
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != b'.' {
                    continue;
                }

                let mut blocks = 0u8;
                if x == 0 || !check_left(grid[y][x - 1]) {
                    blocks |= LEFT;
                }
                if x == grid[y].len() - 1 || !check_right(grid[y][x + 1]) {
                    blocks |= RIGHT;
                }
                if y == 0 || !check_top(grid[y - 1][x]) {
                    blocks |= TOP;
                }
                if y == grid.len() - 1 || !check_bottom(grid[y + 1][x]) {
                    blocks |= BOTTOM;
                }

                let mut blocks2 = 0u8;
                if x == 0 || !check_left2(grid[y][x - 1]) {
                    blocks2 |= LEFT;
                }
                if x == grid[y].len() - 1 || !check_right2(grid[y][x + 1]) {
                    blocks2 |= RIGHT;
                }
                if y == 0 || !check_top2(grid[y - 1][x]) {
                    blocks2 |= TOP;
                }
                if y == grid.len() - 1 || !check_bottom2(grid[y + 1][x]) {
                    blocks2 |= BOTTOM;
                }

                if blocks.count_ones() == 2 {
                    grid[y][x] = match blocks {
                        3 => b'|',
                        5 => b'F',
                        6 => b'7',
                        9 => b'L',
                        10 => b'J',
                        12 => b'-',
                        x => panic!("todo {x}"),
                    };
                    modified = true;
                } else {
                    if blocks2.count_ones() == 2 {
                        grid[y][x] = match blocks2 {
                            3 => b'|',
                            5 => b'F',
                            6 => b'7',
                            9 => b'L',
                            10 => b'J',
                            12 => b'-',
                            x => panic!("todo2 {x}"),
                        };
                        modified = true;
                    }
                }
            }
        }

        if !modified {
            break;
        }
    }

    let mut time = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let base = match grid[y][x] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                b'.' => 0,
                b'#' => 0,
                x => panic!("todo: {}", x as char),
            };

            time += base * (y + x * 1000 + 1);
        }
    }

    println!("Part1: {time}");

    fill_grid(&mut grid, 0, 0);

    Ok(())
}

const TILES: [(u8, u8); 6] = [
    (b'|', (TOP + BOTTOM)),
    (b'-', (LEFT + RIGHT)),
    (b'F', (BOTTOM + RIGHT)),
    (b'7', (LEFT + BOTTOM)),
    (b'L', (TOP + RIGHT)),
    (b'J', (LEFT + TOP)),
];
fn fill_grid(grid: &mut Vec<Vec<u8>>, mut x: usize, mut y: usize) {
    let width = grid[0].len();
    let height = grid.len();
    'outer: while y < height {
        while x < width {
            if grid[y][x] == b'.' {
                break 'outer;
            }
            x += 1;
        }

        x = 0;
        y += 1;
    }

    if y >= height {
        check_loop(grid.clone());
        return;
    }

    let mut blocks = 0u8;
    if x == 0 || !check_left(grid[y][x - 1]) {
        blocks |= LEFT;
    }
    if x == grid[y].len() - 1 || !check_right(grid[y][x + 1]) {
        blocks |= RIGHT;
    }
    if y == 0 || !check_top(grid[y - 1][x]) {
        blocks |= TOP;
    }
    if y == grid.len() - 1 || !check_bottom(grid[y + 1][x]) {
        blocks |= BOTTOM;
    }
    let blocks2 = (!blocks) & 0b1111;

    let mut blocks3 = 0u8;
    if x == 0 || !check_left2(grid[y][x - 1]) {
        blocks3 |= LEFT;
    }
    if x == grid[y].len() - 1 || !check_right2(grid[y][x + 1]) {
        blocks3 |= RIGHT;
    }
    if y == 0 || !check_top2(grid[y - 1][x]) {
        blocks3 |= TOP;
    }
    if y == grid.len() - 1 || !check_bottom2(grid[y + 1][x]) {
        blocks3 |= BOTTOM;
    }
    let blocks4 = (!blocks3) & 0b1111;

    for (t, mask) in TILES {
        if (blocks4 & mask) == blocks4 && (blocks2 & mask) == mask {
            grid[y][x] = t;
            fill_grid(grid, x + 1, y);
        }
    }

    grid[y][x] = b'.';
}

fn check_loop(ggrid: Vec<Vec<u8>>) {
    let mut grid = ggrid.clone();
    let mut x = 0;
    let mut y = 0;
    let mut direction = TOP;

    while grid[y][x] != b' ' {
        let b = grid[y][x];
        grid[y][x] = b' ';
        match b {
            b'|' => {
                if direction == TOP {
                    y -= 1;
                } else {
                    assert_eq!(direction, BOTTOM);
                    y += 1;
                }
            }
            b'-' => {
                if direction == LEFT {
                    x -= 1;
                } else {
                    assert_eq!(direction, RIGHT);
                    x += 1;
                }
            }
            b'F' => {
                if direction == LEFT {
                    y += 1;
                    direction = BOTTOM;
                } else {
                    assert_eq!(direction, TOP);
                    x += 1;
                    direction = RIGHT;
                }
            }
            b'7' => {
                if direction == RIGHT {
                    y += 1;
                    direction = BOTTOM;
                } else {
                    assert_eq!(direction, TOP);
                    x -= 1;
                    direction = LEFT;
                }
            }
            b'L' => {
                if direction == LEFT {
                    y -= 1;
                    direction = TOP;
                } else {
                    assert_eq!(direction, BOTTOM);
                    x += 1;
                    direction = RIGHT;
                }
            }
            b'J' => {
                if direction == RIGHT {
                    y -= 1;
                    direction = TOP;
                } else {
                    assert_eq!(direction, BOTTOM);
                    x -= 1;
                    direction = LEFT;
                }
            }
            x => panic!("todo: '{}'", x as char),
        }
    }

    let res = grid
        .iter()
        .filter(|v| v.iter().filter(|c| **c != b' ' && **c != b'#').count() > 0)
        .count();

    if res == 0 {
        let mut time = 0;
        for y in 0..ggrid.len() {
            for x in 0..ggrid[0].len() {
                let base = match ggrid[y][x] {
                    b'|' => 2,
                    b'-' => 3,
                    b'F' => 5,
                    b'7' => 7,
                    b'L' => 11,
                    b'J' => 13,
                    b'.' => 0,
                    b'#' => 0,
                    x => panic!("todo: '{}'", x as char),
                };

                time += base * (y + x * 1000 + 1);
            }
        }

        println!("Part2: {time}");
        panic!();
    }
}

fn print_grid_09(grid: &Vec<Vec<u8>>) {
    for line in grid {
        for b in line {
            print!("{}", *b as char);
        }
        println!();
    }
}

const TOP_BYTES: [u8; 4] = [b'|', b'.', b'F', b'7'];
fn check_top(byte: u8) -> bool {
    check_against(byte, &TOP_BYTES)
}

const BOTTOM_BYTES: [u8; 4] = [b'|', b'.', b'J', b'L'];
fn check_bottom(byte: u8) -> bool {
    check_against(byte, &BOTTOM_BYTES)
}

const LEFT_BYTES: [u8; 4] = [b'-', b'.', b'L', b'F'];
fn check_left(byte: u8) -> bool {
    check_against(byte, &LEFT_BYTES)
}

const RIGHT_BYTES: [u8; 4] = [b'-', b'.', b'J', b'7'];
fn check_right(byte: u8) -> bool {
    check_against(byte, &RIGHT_BYTES)
}

const TOP_BYTES2: [u8; 3] = [b'|', b'F', b'7'];
fn check_top2(byte: u8) -> bool {
    check_against(byte, &TOP_BYTES2)
}

const BOTTOM_BYTES2: [u8; 3] = [b'|', b'J', b'L'];
fn check_bottom2(byte: u8) -> bool {
    check_against(byte, &BOTTOM_BYTES2)
}

const LEFT_BYTES2: [u8; 3] = [b'-', b'L', b'F'];
fn check_left2(byte: u8) -> bool {
    check_against(byte, &LEFT_BYTES2)
}

const RIGHT_BYTES2: [u8; 3] = [b'-', b'J', b'7'];
fn check_right2(byte: u8) -> bool {
    check_against(byte, &RIGHT_BYTES2)
}

fn check_against(byte: u8, against: &[u8]) -> bool {
    against.contains(&byte)
}

fn day08() -> anyhow::Result<()> {
    let content = std::fs::read_to_string("day08.txt").unwrap();
    let mut iter = content.split("\n");
    let mut seed = iter.next().unwrap().split(": ").nth(1).unwrap().to_string();
    let start = iter
        .next()
        .unwrap()
        .split(": ")
        .nth(1)
        .unwrap()
        .parse::<usize>()?
        - 1;
    let length = iter
        .next()
        .unwrap()
        .split(": ")
        .nth(1)
        .unwrap()
        .parse::<usize>()?;

    let mut offset = 0;
    let mut size = 1;
    while seed.len() < start + length {
        let substr = seed[offset..(offset + size)]
            .chars()
            .rev()
            .collect::<String>();
        seed.push_str(&substr);

        offset += 1;
        size += 1;
    }

    println!("{}", &seed[start..(start + length)]);

    Ok(())
}

#[derive(Debug, Clone)]
enum Action {
    IsAt(i64, i64),
    IsOffset(String, i64, i64),
    IsBetween(String, String),
}

fn day07() -> anyhow::Result<()> {
    let content = std::fs::read_to_string("day07.txt").unwrap();
    let is_at = Regex::new("([A-Z]+) is at ([0-9]+),([0-9]+)").unwrap();
    let is_offset = Regex::new("([A-Z]+) is ([+-][0-9]+),([+-][0-9]+) from ([A-Z]+)").unwrap();
    let is_between = Regex::new("([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let mut actions = HashMap::new();
    for line in content.split("\n") {
        if line.is_empty() {
            continue;
        }
        if is_at.is_match(line) {
            let caps = is_at.captures(line).unwrap();
            actions.insert(
                caps[1].to_string(),
                Action::IsAt(
                    caps[2].parse::<i64>().unwrap(),
                    caps[3].parse::<i64>().unwrap(),
                ),
            );
        } else if is_offset.is_match(line) {
            let caps = is_offset.captures(line).unwrap();
            actions.insert(
                caps[1].to_string(),
                Action::IsOffset(
                    caps[4].to_string(),
                    caps[2].parse::<i64>().unwrap(),
                    caps[3].parse::<i64>().unwrap(),
                ),
            );
        } else if is_between.is_match(line) {
            let caps = is_between.captures(line).unwrap();
            actions.insert(
                caps[1].to_string(),
                Action::IsBetween(caps[2].to_string(), caps[3].to_string()),
            );
        }
    }

    loop {
        if let Some(Action::IsAt(x, y)) = actions.get("SHOVEL") {
            break;
        }
        let prev = actions.clone();
        for action in actions.iter_mut() {
            match action.1 {
                Action::IsAt(_, _) => {}
                Action::IsOffset(target, px, py) => {
                    if let Some(Action::IsAt(x, y)) = prev.get(target) {
                        *action.1 = Action::IsAt(*x + *px, *y + *py);
                    }
                }
                Action::IsBetween(l, r) => {
                    if let Some(Action::IsAt(x1, y1)) = prev.get(l)
                        && let Some(Action::IsAt(x2, y2)) = prev.get(r)
                    {
                        *action.1 = Action::IsAt((x1 + x2) / 2, (y1 + y2) / 2);
                    }
                }
            }
        }
    }
    println!("SHOVEL: {:?}", actions.get("SHOVEL"));

    Ok(())
}

const SIDE: usize = 41;
fn day06() -> anyhow::Result<()> {
    let content = read_to_string("day06.txt")?;
    let part1 = false;

    let mut links = HashMap::new();

    for line in content.split("\n") {
        if line.is_empty() {
            continue;
        }

        let mut x = line.split("-");
        let xxx = x.next();
        let one = xxx.unwrap().parse::<u16>().unwrap();

        let others = x.next().unwrap();
        for y in others.split(",") {
            let two = y.parse::<u16>().unwrap();

            links.entry(one).or_insert(vec![]).push(two);
            links.entry(two).or_insert(vec![]).push(one);
        }
    }

    if part1 {
        while links.len() > 1 {
            let keys = links
                .iter()
                .filter(|(_, b)| b.len() < 4)
                .map(|(a, _)| *a)
                .collect::<Vec<_>>();

            for entry in links.iter_mut() {
                for k in &keys {
                    entry.1.retain(|v| v != k);
                }
            }

            for k in &keys {
                links.remove(k);
            }
        }

        println!("FOUND {:?}", links);
    } else {
        let mut grid = [[0u16; SIDE]; SIDE];
        let mut done: Vec<u16> = vec![];

        for y in 0..SIDE {
            for x in 0..SIDE {
                let value = if x == 0 {
                    if y == 0 {
                        // top left
                        let entry = links
                            .iter()
                            .find(|(a, b)| b.len() == 2 && !done.contains(&a));
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    } else if y == SIDE - 1 {
                        // bottom left
                        let top = grid[y - 1][x];
                        let entry = links
                            .iter()
                            .find(|(a, b)| b.len() == 2 && b.contains(&top) && !done.contains(&a));
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    } else {
                        // left side
                        let top = grid[y - 1][x];
                        let entry = links
                            .iter()
                            .find(|(a, b)| b.len() == 3 && b.contains(&top) && !done.contains(&a));
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    }
                } else if x == SIDE - 1 {
                    if y == 0 {
                        // top right
                        let left = grid[y][x - 1];
                        let entry = links
                            .iter()
                            .find(|(a, b)| b.len() == 2 && b.contains(&left) && !done.contains(&a));
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    } else if y == SIDE - 1 {
                        // bottom right
                        let left = grid[y][x - 1];
                        let top = grid[y - 1][x];
                        let entry = links.iter().find(|(a, b)| {
                            b.len() == 2
                                && b.contains(&top)
                                && b.contains(&left)
                                && !done.contains(&a)
                        });
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    } else {
                        // right side
                        let left = grid[y][x - 1];
                        let top = grid[y - 1][x];
                        let entry = links.iter().find(|(a, b)| {
                            b.len() == 3
                                && b.contains(&top)
                                && b.contains(&left)
                                && !done.contains(&a)
                        });
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    }
                } else {
                    if y == 0 {
                        // top row
                        let left = grid[y][x - 1];
                        let entry = links
                            .iter()
                            .find(|(a, b)| b.len() == 3 && b.contains(&left) && !done.contains(&a));
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    } else if y == SIDE - 1 {
                        // bottom row
                        let left = grid[y][x - 1];
                        let top = grid[y - 1][x];
                        let entry = links.iter().find(|(a, b)| {
                            b.len() == 3
                                && b.contains(&top)
                                && b.contains(&left)
                                && !done.contains(&a)
                        });
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    } else {
                        // middle
                        let left = grid[y][x - 1];
                        let top = grid[y - 1][x];
                        let entry = links.iter().find(|(a, b)| {
                            b.len() == 4
                                && b.contains(&top)
                                && b.contains(&left)
                                && !done.contains(&a)
                        });
                        done.push(*entry.unwrap().0);
                        *entry.unwrap().0
                    }
                };

                grid[y][x] = value;
            }
        }

        let mut done = done;
        done.sort();
        done.dedup();
        if done.len() == SIDE * SIDE {
            for (y, r) in grid.iter().enumerate() {
                for (x, v) in r.iter().enumerate() {
                    if *v == 0 || *v == 1 || *v == 2 || *v == 3 {
                        println!("0°)   {v} => {x} x {y}");
                        println!("90°)  {v} => {} x {}", SIDE - y, x);
                        println!("180°) {v} => {} x {}", SIDE - x, SIDE - y);
                        println!("270°) {v} => {} x {}", y, SIDE - x);
                    }
                }
            }
        }
    }

    Ok(())
}

fn print_grid(grid: &[[u16; SIDE]; SIDE]) {
    for y in grid {
        for x in y {
            print!("{x:04} ");
        }
        println!();
    }
    println!("--------------");
}

#[derive(Debug)]
enum Operation {
    Number(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Octal,
}

fn day05() -> anyhow::Result<()> {
    let content = read_to_string("day05.txt")?;
    let content = content.trim();

    let mut operations = vec![];

    for line in content.split(" ") {
        let data = line.trim_matches(&['[', ']']);

        if data.starts_with('*') {
            operations.push(Operation::Mul(data[1..].parse::<u64>()?));
        } else if data.starts_with('/') {
            operations.push(Operation::Div(data[1..].parse::<u64>()?));
        } else if data == "bksp" {
            operations.push(Operation::Div(10));
        } else if data == "oct" {
            operations.push(Operation::Octal);
        } else if data.contains("->") {
            let mut split = data.split("->");
            let before = split.next().unwrap();
            let after = split.next().unwrap();
            operations.push(Operation::Replace(before.into(), after.into()));
        } else {
            operations.push(Operation::Number(data.parse::<u64>()?));
        }
    }

    let mut values = HashSet::new();
    values.insert(0);
    // execute_operations(0, &operations, 3, &mut values); // day 1
    execute_operations(0, &operations, 999999, &mut values); // day 2
    let result = values.iter().sum::<u64>();
    println!("{result}");

    Ok(())
}

fn execute_operations(
    value: u64,
    operations: &Vec<Operation>,
    depth: u64,
    result: &mut HashSet<u64>,
) {
    if depth > 0 {
        let old_value = value;
        for op in operations {
            let mut new_value = value;
            match op {
                Operation::Number(i) => {
                    new_value = new_value * 10 + i;
                }
                Operation::Mul(i) => {
                    new_value = value * i;
                }
                Operation::Div(i) => {
                    new_value = new_value / i;
                }
                Operation::Replace(a, b) => {
                    if new_value == 0 && a == "0" {
                        new_value = b.parse::<u64>().unwrap();
                    } else {
                        new_value = format!("{new_value}").replace(a, b).parse::<u64>().unwrap();
                    }
                }
                Operation::Octal => {
                    new_value = format!("{new_value:o}").parse::<u64>().unwrap();
                }
            }

            // if new_value != old_value { // day 1
            if new_value < 10000 && !result.contains(&new_value) {
                // day 2
                result.insert(new_value);
                execute_operations(new_value, operations, depth - 1, result);
            }
        }
    }
}

fn day04() -> anyhow::Result<()> {
    let mut content = read_to_string("day04.txt")?;

    let mut result = 0;
    let part1 = false;

    if part1 {
        for line in content.split("\n") {
            if line.len() == 0 {
                continue;
            }

            let letters = line
                .bytes()
                .sorted()
                .unique()
                .filter(|c| *c != b'?')
                .collect::<Vec<_>>();
            let count = letters.len();

            let trimmed = line.trim_end_matches('?');
            if count < 2 {
                // ??? and ??b???? = 1 instruction
                result += 1;
            } else {
                let mut iter = trimmed.bytes().collect::<Vec<_>>();
                let instructions = replace_string_with(&mut iter, &letters);
                result += instructions;
            }
        }
    } else {
        let content = content.replace("\n", "");
        let content = content.as_bytes();

        let len = content.len();
        'outer: for i in 1..len {
            for (a, b) in content[0..(len - i)].iter().zip(&content[i..]) {
                if *a != b'?' && *b != b'?' && a != b {
                    continue 'outer;
                }
            }

            if potential_match(&content[0..(len - i)], &content[i..]) {
                let mut new_content = vec![0u8; len];
                new_content.copy_from_slice(&content);
                let mut good = true;
                let mut overlap_size = i;
                while overlap_size < len {
                    if !copy_overlap(&mut new_content, overlap_size) {
                        good = false;
                        break;
                    }

                    overlap_size += i;
                }

                if good {
                    result = i;
                    break;
                }
            }
        }
    }

    println!("{result}");

    Ok(())
}

fn copy_overlap(content: &mut Vec<u8>, offset: usize) -> bool {
    let mut partial_content = vec![0u8; offset];
    for i in 0..content.len() {
        if content[i] != b'?' && content[i % offset] != b'?' && content[i] != content[i % offset] {
            println!("abort overlapping");
            return false;
        }

        partial_content[i % offset] = if content[i] != b'?' {
            content[i]
        } else {
            content[i % offset]
        };
    }

    let mut partial_content = partial_content.repeat((content.len() / offset) + 1);
    partial_content.truncate(content.len());

    if potential_match(content, &partial_content) {
        content.swap_with_slice(partial_content.as_mut_slice());
        true
    } else {
        false
    }
}

fn potential_match(left: &[u8], right: &[u8]) -> bool {
    let len = left.len();
    for (a, b) in left.iter().zip(right) {
        if *a != b'?' && *b != b'?' && a != b {
            return false;
        }
    }

    true
}

fn replace_string_with(text: &mut [u8], letters: &Vec<u8>) -> usize {
    if let Some(index) = text.iter().position(|c| *c == b'?') {
        let mut best = 99999;

        for c in letters {
            text[index] = *c;
            // println!("testing: {}", str::from_utf8(text).unwrap());
            let ret = replace_string_with(text, letters);
            if ret < best {
                // println!(
                //     "BEST CURRENT ({best} -> {ret}): {}",
                //     str::from_utf8(text).unwrap()
                // );
            }
            text[index] = b'?';
            best = best.min(ret);
        }

        return best;
    }

    let len = text.len();
    for i in 1..len {
        //println!("debug: {} vs {}", &text[0..(len - i)], &text[i..]);
        if text[0..(len - i)] == text[i..] {
            return i;
        }
    }

    text.len()
}

fn day03() -> anyhow::Result<()> {
    let content = read_to_string("day03.txt")?;

    let grid = content
        .trim()
        .split("\n")
        .map(|x| x.bytes().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let width = grid[0].len();
    let height = grid.len();
    let min_side = width.min(height);
    let mut counter = 0;
    for y in 0..(height - 1) {
        for x in 0..(width - 1) {
            for i in 1..min_side {
                if x + i >= width {
                    break;
                }
                if y + i >= height {
                    break;
                }

                for r in 0..i {
                    if grid[y][x + r] == b'#'
                        && grid[y + i - r][x] == b'#'
                        && grid[y + r][x + i] == b'#'
                        && grid[y + i][x + i - r] == b'#'
                    {
                        counter += 1;
                    }
                }
            }
        }
    }

    println!("{counter}");

    Ok(())
}

// roygbv
fn day02() -> anyhow::Result<()> {
    let content = read_to_string("day02.txt")?;

    let mut mapping = HashMap::new();
    mapping.insert(
        b'r',
        HashMap::from([
            (b'r', 6),
            (b'o', 1),
            (b'y', 2),
            (b'g', 3),
            (b'b', 4),
            (b'v', 5),
        ]),
    );
    mapping.insert(
        b'o',
        HashMap::from([
            (b'r', 5),
            (b'o', 6),
            (b'y', 1),
            (b'g', 2),
            (b'b', 3),
            (b'v', 4),
        ]),
    );
    mapping.insert(
        b'y',
        HashMap::from([
            (b'r', 4),
            (b'o', 5),
            (b'y', 6),
            (b'g', 1),
            (b'b', 2),
            (b'v', 3),
        ]),
    );
    mapping.insert(
        b'g',
        HashMap::from([
            (b'r', 3),
            (b'o', 4),
            (b'y', 5),
            (b'g', 6),
            (b'b', 1),
            (b'v', 2),
        ]),
    );
    mapping.insert(
        b'b',
        HashMap::from([
            (b'r', 2),
            (b'o', 3),
            (b'y', 4),
            (b'g', 5),
            (b'b', 6),
            (b'v', 1),
        ]),
    );
    mapping.insert(
        b'v',
        HashMap::from([
            (b'r', 1),
            (b'o', 2),
            (b'y', 3),
            (b'g', 4),
            (b'b', 5),
            (b'v', 6),
        ]),
    );

    let weight = HashMap::from([
        (b'r', 1),
        (b'o', 6),
        (b'y', 5),
        (b'g', 4),
        (b'b', 3),
        (b'v', 2),
    ]);
    let valid = [b'r', b'o', b'y', b'g', b'b', b'v'];
    let content = content
        .bytes()
        .filter(|b| valid.contains(b))
        .sorted_by(|a, b| Ord::cmp(&weight[a], &weight[b]))
        .map(char::from)
        .collect::<String>();

    let mut curr = b'r';
    let mut index = 0;
    for c in content.bytes() {
        match c {
            b'r' | b'o' | b'y' | b'g' | b'b' | b'v' => {
                index += mapping[&curr][&c];
                curr = c;
            }
            _ => {}
        }
    }

    println!("{index}");

    Ok(())
}

fn day01() -> anyhow::Result<()> {
    let content = read_to_string("day01.txt")?;

    let value: u64 = content
        .split("\n")
        .map(str::parse::<u64>)
        .flatten()
        .sorted()
        .dedup_with_count()
        //.sorted_by(|(a1, _), (b1, _)| Ord::cmp(&b1, &a1)) // part 1
        .sorted_by(|(a1, _), (b1, _)| Ord::cmp(&a1, &b1)) // part 2
        .take(3)
        .map(|(_, b)| b)
        .product();
    println!("{value}");

    Ok(())
}
