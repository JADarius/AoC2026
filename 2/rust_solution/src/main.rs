use std::collections::HashMap;
use std::fs::File;
use std::io::prelude::*;

#[cfg(all(feature = "first_part", feature = "second_part"))]
compile_error!("Select only one part");

#[cfg(not(any(feature = "first_part", feature = "second_part")))]
compile_error!("Select at least one part");

#[cfg(feature = "first_part")]
fn solve(contents: &str) -> i32 {
    let paths: HashMap<char, i32> =
        HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);
    let mut prev: char = 'r';

    contents.trim_end().chars().fold(0, |acc, waypoint| {
        let diff: i32 = if paths[&waypoint] - paths[&prev] <= 0 {
            6 + paths[&waypoint] - paths[&prev]
        } else {
            paths[&waypoint] - paths[&prev]
        };
        prev = waypoint;
        acc + diff
    })
}

#[cfg(feature = "second_part")]
fn solve(contents: &str) -> i32 {
    let mut waypoint_count: HashMap<char, i32> =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);
    let order_check: Vec<char> = Vec::from(['v', 'b', 'g', 'y', 'o']);
    let mut distance = 5;

    for waypoint in contents.trim_end().chars() {
        *waypoint_count.entry(waypoint).or_insert(0) += 1;
    }

    let mut sum: i32 = 6 * *waypoint_count.entry('r').or_default();

    for waypoint in order_check {
        if *waypoint_count.entry(waypoint).or_default() == 0 {
            distance -= 1;
        } else {
            sum += 6 * (*waypoint_count.entry(waypoint).or_default() - 1) + distance;
            distance = 5;
        }
    }

    sum
}

fn main() -> std::io::Result<()> {
    let mut file = File::open("data.in")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let sum = solve(&contents);

    println!("The sum is {sum}");

    Ok(())
}
