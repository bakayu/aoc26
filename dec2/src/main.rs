use std::{
    env,
    io::{BufRead, stdin},
};

fn main() {
    println!("Day 2!!\n");
    let flag_optimize = env::args().nth(1).as_deref() == Some("opt");

    let mut reader = stdin().lock();
    let mut input = String::new();
    match reader.read_line(&mut input) {
        Ok(size) => println!("read: {size} instructions"),
        Err(e) => panic!("failed to read: {e}"),
    }

    let res = if flag_optimize {
        calculate_opt(&input)
    } else {
        calculate_normal(&input)
    };

    println!("total distance traveled : {res}");
}

fn calculate_normal(input: &String) -> u32 {
    let mut res = 0;
    let mut curr_pos = 0;
    for char in input.chars() {
        let next_pos = match color_index(char) {
            Some(num) => num,
            None => continue,
        };
        res += move_forward(curr_pos, next_pos);
        curr_pos = next_pos;
    }
    res
}

fn calculate_opt(input: &String) -> u32 {
    let mut freq = [0; 6];
    for char in input.chars() {
        if let Some(index) = color_index(char) {
            freq[index as usize] += 1;
        }
    }
    let mut res = 0;
    let mut curr_pos = 0;
    for index in [0, 5, 4, 3, 2, 1] {
        if freq[index] > 0 {
            res += move_forward(curr_pos, index as u32);
            res += (freq[index] - 1) * 6;
            curr_pos = index as u32;
        }
    }
    res
}

fn move_forward(curr_pos: u32, next_pos: u32) -> u32 {
    (next_pos + 5 - curr_pos) % 6 + 1
}

fn color_index(c: char) -> Option<u32> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}
