use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn aoc02() {
    let file = File::open("./input/02.txt").unwrap();
    let mut reader = BufReader::new(file);
    let mut line= String::new();
    reader.read_line(&mut line).unwrap();

    let ranges = line.split(",");

    let mut cnt1 = 0;
    let mut cnt2 = 0;

    for r in ranges {
        let ids:Vec<i64> = r.split("-").map(|n| n.parse::<i64>().unwrap()).collect();

        for i in ids[0]..(ids[1] + 1) {
            let idx = i.to_string();

            if idx[..(idx.len() / 2)] == idx[(idx.len() / 2)..] {
                cnt1 += i;
            }

            for j in (1..((idx.len() / 2) + 1)).rev() {
                let mut flag = false;
                if idx.len() % j == 0 {
                    let chunks = idx.as_bytes()
                        .chunks(j)
                        .map(str::from_utf8)
                        .collect::<Result<Vec<&str>, _>>()
                        .unwrap();
                    let parts: HashSet<&str> = HashSet::from_iter(chunks);
                    if parts.len() == 1 {
                        flag = true;
                        cnt2 += i;
                    }
                }
                if flag {
                    break;
                }
            }
        }
    }

    println!("Part 1: {}, Part 2: {}", cnt1, cnt2);
}