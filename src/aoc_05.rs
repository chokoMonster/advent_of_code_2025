use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn aoc05() {
    let f1 = File::open("./input/05.txt").unwrap();
    let f2 = File::open("./input/05_2.txt").unwrap();
    let reader1 = BufReader::new(f1);
    let reader2 = BufReader::new(f2);

    let mut fresh_ranges:Vec<(u64, u64)> = Vec::new();
    let mut ingredients:Vec<u64> = Vec::new();

    for line in reader1.lines() {
        let line = line.unwrap();
        let r:Vec<&str> = line.split("-").collect();
        fresh_ranges.push((r[0].parse::<u64>().unwrap(), r[1].parse::<u64>().unwrap()));
    }
    for line in reader2.lines() {
        ingredients.push(line.unwrap().parse::<u64>().unwrap());
    }

    fresh_ranges.sort_by(|a, b| a.0.cmp(&b.0));

    let mut cnt1 = 0;
    for ing in ingredients {
        for range in fresh_ranges.clone() {
            if ing >= range.0 && ing <= range.1 {
                cnt1 += 1;
                break
            }
        }
    }

    let mut cnt2 = 0;
    let mut i = 0;
    while i < fresh_ranges.len() {
        let i_min = fresh_ranges[i].0;
        let mut i_max = fresh_ranges[i].1;

        let mut j = i + 1;
        while j < fresh_ranges.len() {
            if fresh_ranges[j].1 <= i_max {
                fresh_ranges.remove(j);
                continue;
            }
            if fresh_ranges[j].0 <= i_max {
                i_max = fresh_ranges[j].0 - 1;
            }
            j += 1;
        }
        cnt2 += i_max + 1 - i_min;
        i += 1;
    }

    println!("Part 1: {}", cnt1);
    println!("Part 2: {}", cnt2);
}