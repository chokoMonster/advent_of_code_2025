use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn aoc04() {
    let file = File::open("./input/04.txt").unwrap();
    let reader = BufReader::new(file);

    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in reader.lines() {
        grid.push(line.unwrap().chars().collect());
    }

    let cnt1 = count_rolls(&mut grid.clone(), 1);
    let cnt2 = count_rolls(&mut grid, 2);

    println!("Part 1: {}", cnt1);
    println!("Part 2: {}", cnt2);
}

fn count_rolls(grid: &mut Vec<Vec<char>>, mode: usize) -> i32 {
    let mut cnt = 0;
    let mut flag = true;
    while flag {
        flag = false;
        let grid2 = grid.clone();
        for (r, row) in grid2.iter().enumerate() {
            for (c, roll) in row.iter().enumerate() {
                if !roll.eq(&'@') {
                    continue;
                }
    
                let mut rolls = 0;
                if r > 0 && c > 0 && grid[r - 1][c - 1] == '@' {
                    rolls += 1
                }
                if r > 0 && grid[r - 1][c] == '@' {
                    rolls += 1
                }
                if r > 0 && c < row.len() - 1 && grid[r - 1][c + 1] == '@' {
                    rolls += 1
                }
                if c > 0 && grid[r][c - 1] == '@' {
                    rolls += 1
                }
                if c < row.len() - 1 && grid[r][c + 1] == '@' {
                    rolls += 1
                }
                if r < grid.len() - 1 && c > 0 && grid[r + 1][c - 1] == '@' {
                    rolls += 1
                }
                if r < grid.len() - 1 && grid[r + 1][c] == '@' {
                    rolls += 1
                }
                if r < grid.len() - 1 && c < row.len() - 1 && grid[r + 1][c + 1] == '@' {
                    rolls += 1
                }
    
                if rolls < 4 {
                    cnt += 1;
                    if mode == 2 {
                        grid[r][c] = '.';
                        flag = true;
                    }
                }
            }
        }
    }
    cnt
}