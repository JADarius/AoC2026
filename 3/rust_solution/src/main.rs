use std::fs::File;
use std::io::prelude::*;

#[cfg(all(feature = "first_part", feature = "second_part"))]
compile_error!("Select only one part");

#[cfg(not(any(feature = "first_part", feature = "second_part")))]
compile_error!("Select at least one part");

fn get_matrix(contents: &str) -> Vec<Vec<char>> {
    contents
        .split('\n')
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>()
}

#[cfg(feature = "first_part")]
fn solve(contents: &str) -> Result<i32, &'static str> {
    let tree_matrix = get_matrix(contents);
    let mut sq_count: i32 = 0;

    for x in 0..tree_matrix[0].len() {
        for y in 0..tree_matrix.len() {
            if tree_matrix[x][y] == '#' {
                for z in 1..tree_matrix[0].len() {
                    if x + z >= tree_matrix[0].len() || y + z >= tree_matrix.len() {
                        break;
                    }
                    if tree_matrix[x + z][y] == '#'
                        && tree_matrix[x][y + z] == '#'
                        && tree_matrix[x + z][y + z] == '#'
                    {
                        sq_count += 1;
                    }
                }
            }
        }
    }

    Ok(sq_count)
}

#[cfg(feature = "second_part")]
fn solve(contents: &str) -> Result<i32, &'static str> {
    let tree_matrix = get_matrix(contents);
    let mut sq_count: i32 = 0;

    for x in 0..tree_matrix[0].len() {
        for y in 0..tree_matrix.len() {
            if tree_matrix[x][y] == '#' {
                for z in x..tree_matrix.len() {
                    for t in (y + 1)..tree_matrix.len() {
                        if tree_matrix[z][t] == '#' {
                            let x_diff = z - x;
                            let y_diff = t - y;
                            if y_diff > x || t + x_diff >= tree_matrix.len() {
                                continue;
                            }
                            if tree_matrix[x - y_diff][y + x_diff] == '#'
                                && tree_matrix[z - y_diff][t + x_diff] == '#'
                            {
                                sq_count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(sq_count)
}

fn main() -> std::io::Result<()> {
    let mut file = File::open("data.in")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    match solve(&contents) {
        Ok(result) => println!("The result is {result}"),
        Err(err) => eprintln!("Failed with error: {err}"),
    }

    Ok(())
}
