use std::fs::File;
use std::io::prelude::*;

#[cfg(all(feature = "first_part", feature = "second_part"))]
compile_error!("Select only one part");

#[cfg(not(any(feature = "first_part", feature = "second_part")))]
compile_error!("Select at least one part");

fn get_shortest_pat(bar_code: &str) -> Option<(Vec<char>, i32)> {
    let line_chars = bar_code.chars().collect::<Vec<char>>();
    for pat_size in 1..=line_chars.len() {
        let mut pat = vec!['?'; pat_size];
        let found = line_chars.iter().enumerate().find(|(idx, curr_char)| {
            if **curr_char != '?' {
                if pat[*idx % pat_size] != '?' && pat[*idx % pat_size] != **curr_char {
                    true
                } else {
                    pat[*idx % pat_size] = **curr_char;
                    false
                }
            } else {
                false
            }
        });
        if found.is_none() {
            println!("{} -> {}", bar_code, pat_size);
            return Some((pat, pat_size as i32));
        }
    }
    None
}

#[cfg(feature = "first_part")]
fn solve(contents: &str) -> Result<i32, &'static str> {
    let sum = contents
        .lines()
        .fold(0, |acc, line| match get_shortest_pat(line) {
            Some((_, count)) => acc + count,
            None => acc,
        });

    Ok(sum)
}

#[cfg(feature = "second_part")]
fn solve(contents: &str) -> Result<i32, &'static str> {
    let bar_code = contents.lines().collect::<String>();
    if let Some((_, sum)) = get_shortest_pat(&bar_code) {
        Ok(sum)
    } else {
        Ok(0)
    }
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
