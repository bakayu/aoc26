use std::{
    env,
    fs::File,
    io::{self, BufRead, BufReader, stdin},
    result::Result,
};

fn main() -> io::Result<()> {
    println!("day 3!!!\n");

    let args: Vec<String> = env::args().skip(1).collect();
    let read_from_file = args.iter().any(|a| a == "file");

    let reader: Box<dyn BufRead> = if read_from_file {
        let file = File::open("input.txt")?;
        Box::new(BufReader::new(file))
    } else {
        Box::new(BufReader::new(stdin().lock()))
    };

    let check_for_rotated = args.iter().any(|a| a == "rotate");

    let grid: Vec<Vec<char>> = reader
        .lines()
        .map(|line| line.map(|l| l.chars().collect()))
        .collect::<Result<_, _>>()?;
    println!("{}x{} grid loaded\n", grid.len(), grid[0].len());

    let mut res = 0;

    let rows = grid.len();
    let cols = grid[0].len();
    if !check_for_rotated {
        let limit = rows.min(cols);
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] == '#' {
                    res += can_form_squares(&grid, r, c, limit);
                }
            }
        }
    } else {
        let mut trees: Vec<(i32, i32)> = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] == '#' {
                    trees.push((r as i32, c as i32));
                }
            }
        }
        let is_tree = |r: i32, c: i32| {
            grid.get(r as usize)
                .and_then(|row| row.get(c as usize))
                .is_some_and(|&ch| ch == '#')
        };

        for (i, &(r1, c1)) in trees.iter().enumerate() {
            for &(r2, c2) in &trees[i + 1..] {
                let (dr, dc) = (r2 - r1, c2 - c1);

                if is_tree(r1 + dc, c1 - dr) && is_tree(r2 + dc, c2 - dr) {
                    res += 1;
                }
            }
        }
        res /= 2;
    }

    println!("result: {}", res);
    Ok(())
}

fn can_form_squares(grid: &Vec<Vec<char>>, i: usize, j: usize, limit: usize) -> u32 {
    let mut res = 0;
    for cursor in 1..=limit {
        if i + cursor >= grid.len() || j + cursor >= grid[0].len() {
            break;
        }

        if grid[i + cursor][j] == '#'
            && grid[i][j + cursor] == '#'
            && grid[i + cursor][j + cursor] == '#'
        {
            res += 1;
        }
    }
    res
}
