use std::collections::HashSet;
use std::fs::File;
use std::io::prelude::*;

use crate::Button::Append;

#[cfg(all(feature = "first_part", feature = "second_part"))]
compile_error!("Select only one part");

#[cfg(not(any(feature = "first_part", feature = "second_part")))]
compile_error!("Select at least one part");

enum Button {
    Append(i32),
    Mul(i32),
    Div(i32),
    Replace(i32, i32),
    Oct,
    Bksp,
}

impl Button {
    fn apply(&self, num: i32) -> i32 {
        match self {
            Button::Append(operation) => num * 10 + operation,
            Button::Mul(operation) => num * operation,
            Button::Div(operation) => num / operation,
            Button::Replace(pat, subst) => num
                .to_string()
                .replace(&pat.to_string(), &subst.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{:o}", num).parse().unwrap(),
            Button::Bksp => num / 10,
        }
    }
}

impl TryFrom<&str> for Button {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.strip_circumfix('[', ']') {
            Some(command) => {
                if command == "oct" {
                    Ok(Button::Oct)
                } else if command == "bksp" {
                    Ok(Button::Bksp)
                } else if let Some(number) = command.strip_prefix('*') {
                    match number.parse::<i32>() {
                        Ok(number) => Ok(Button::Mul(number)),
                        Err(_) => Err("Invalid number"),
                    }
                } else if let Some(number) = command.strip_prefix('/') {
                    match number.parse::<i32>() {
                        Ok(number) => Ok(Button::Div(number)),
                        Err(_) => Err("Invalid number"),
                    }
                } else if let Some((lnumber, rnumber)) = command.split_once("->") {
                    match (lnumber.parse::<i32>(), rnumber.parse::<i32>()) {
                        (Ok(lnumber), Ok(rnumber)) => Ok(Button::Replace(lnumber, rnumber)),
                        _ => Err("Invalid number"),
                    }
                } else {
                    match command.parse::<i32>() {
                        Ok(number) => Ok(Append(number)),
                        Err(_) => Err("Invalid number"),
                    }
                }
            }
            None => Err("The button must be enclosed in []"),
        }
    }
}

fn get_possible_nums(buttons: &Vec<Button>, num: i32, all_nums: &mut HashSet<i32>) -> HashSet<i32> {
    let mut possible_nums: HashSet<i32> = HashSet::new();
    for button in buttons {
        let value = button.apply(num);
        #[cfg(feature = "second_part")]
        if value > 9999 {
            continue;
        }
        if all_nums.insert(value) {
            possible_nums.insert(button.apply(num));
        }
    }
    possible_nums
}

fn get_possible_nums_layer(buttons: &Vec<Button>, nums: Vec<i32>, all_nums: &mut HashSet<i32>) -> HashSet<i32> {
    let mut possible_nums: HashSet<i32> = HashSet::new();
    for num in nums {
        possible_nums.extend(get_possible_nums(buttons, num, all_nums));
    }
    possible_nums
}

#[cfg(feature = "first_part")]
fn solve(contents: &str) -> Result<i32, &'static str> {
    let buttons = contents
        .split_ascii_whitespace()
        .map(|button| Button::try_from(button).unwrap())
        .collect::<Vec<Button>>();
    let mut seen_numbers: HashSet<i32> = HashSet::new();
    seen_numbers.insert(0);

    let mut possible_nums = get_possible_nums_layer(&buttons, vec![0], &mut seen_numbers);

    for _ in 0..2 {
        possible_nums = get_possible_nums_layer(&buttons, possible_nums.into_iter().collect(), &mut seen_numbers);
    }

    let sum = seen_numbers.iter().sum();
    Ok(sum)
}

#[cfg(feature = "second_part")]
fn solve(contents: &str) -> Result<i32, &'static str> {
    let buttons = contents
        .split_ascii_whitespace()
        .map(|button| Button::try_from(button).unwrap())
        .collect::<Vec<Button>>();
    let mut seen_numbers: HashSet<i32> = HashSet::new();
    seen_numbers.insert(0);

    let mut possible_nums = get_possible_nums_layer(&buttons, vec![0], &mut seen_numbers);

    while !possible_nums.is_empty() {
        possible_nums = get_possible_nums_layer(&buttons, possible_nums.into_iter().collect(), &mut seen_numbers);
    }

    let sum = seen_numbers.iter().sum();
    Ok(sum)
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
