//use clap::Parser;
//use std::path::PathBuf;
//use std::time::Instant;
use std::io;
use std::fs;

//#[derive(Parser)]
//struct  Cli {
//    /// Path to the input text file
//    path: PathBuf,
//}

fn main() {
    // println!("Hello, world!");
    //let t_start = Instant::now();

    println!("<| Advent of Code 2025 |>");
    println!("\tDay 1: Secret Entrance");

    let mut location = String::new();
    io::stdin()
        .read_line(&mut location)
        .expect("Failed to read line!");

    let instructions = 
        fs::read_to_string(location.trim())
        .expect("Should have been able to read the file");

    let mut dial: i32 = 50;
    let mut password: i16 = 0;

    for rule in instructions.split('\n') {
        if rule == "" { break; }

        let (direction, val) = rule.split_at(1);
        let steps: i32 = val.parse().unwrap_or(0);

        if direction == "R" {
            dial = (dial + steps) % 100
        } else {
            dial = (dial - steps).rem_euclid(100);
        }

        if dial == 0 { password += 1; }
        
    }

    println!("--> The final dial position is [{dial}].");
    println!("--> The secret password is [{password}].");

}
