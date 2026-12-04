#![allow(unused)]
use itertools::Itertools;
use std::{collections::HashMap, fs::read_to_string};

fn main() -> anyhow::Result<()> {
    day04()?;

    Ok(())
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
