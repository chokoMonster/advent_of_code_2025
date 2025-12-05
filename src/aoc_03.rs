use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn aoc03() {
    let file = File::open("./input/03.txt").unwrap();
    let reader = BufReader::new(file);

    let mut overall_voltage1 = 0;
    let mut overall_voltage2 = 0;
    for line in reader.lines() {
        let line = line.unwrap();
        let mut batteries:Vec<usize> = line.trim().chars().map(|n| n.to_digit(10).unwrap() as usize).collect();
        overall_voltage1 += get_highest_voltage(&mut batteries.clone(), &mut 1);
        overall_voltage2 += get_highest_voltage(&mut batteries, &mut 11);
    }

    println!("Part 1: {}", overall_voltage1);
    println!("Part 2: {}", overall_voltage2);
}

fn get_highest_voltage(batts: &mut Vec<usize>, i: &mut i8) -> i64 {
    let mut voltage = String::new();
    while *i >= 0 {
        let batteries_part = Vec::from_iter(batts[0..batts.len()-*i as usize].iter().cloned());
        let (index_max, value_max) = batteries_part
            .iter()
            .enumerate()
            .fold(None, |acc, (i, &val)| {
                match acc {
                    None => Some((i, val)),
                    Some((_, best_val)) if val > best_val => Some((i, val)),
                    Some(_) => acc,
                }
            })
            .unwrap();

        voltage.push_str(value_max.to_string().as_str());
        batts.drain(0..index_max + 1);
        *i -= 1;
    }
    voltage.parse().unwrap()
}
