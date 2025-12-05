use std::fs::File;
use std::io::{prelude::*, BufReader};

pub fn aoc01() {
    let file = File::open("./input/01.txt").unwrap();
    let reader = BufReader::new(file);

    let mut c = 50;
    let mut s1 = 0;
    let mut s2 = 0;

    for l in reader.lines() {
        let mut c_old = c;

        let line = l.unwrap();
        let mut line = line.chars();
        let direction = line.next().unwrap();

        let x: i32 = line.collect::<String>().parse::<i32>().unwrap();
        if direction == 'R' {
            c += x;
        } else {
            c -= x;
        }

        while c < 0 {
            if c_old != 0 {
                s2 += 1;
            }
            c_old = c;
            c = 100 + c;
        }

        if c >= 100 {
            while c >= 100 {
                s2 += 1;
                c = c - 100;
            }
            if c == 0 {
                s2 -= 1;
            }
        }

        if c == 0 {
            s1 += 1;
            s2 += 1;
        }
    }

    println!("Part 1: {}, Part 2: {}", s1, s2);
}