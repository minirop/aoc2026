#![allow(unused)]
use itertools::Itertools;
use std::{collections::HashMap, fs::read_to_string};

fn main() -> anyhow::Result<()> {
    day03()?;

    Ok(())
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
