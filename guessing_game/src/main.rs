use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("**Guess the number**");

    let random_number = rand::rng().random_range(1..=100);

    // println!("Random generated number: {random_number}");

    loop {
        let mut guess = String::new();

        println!("Please guess a number: ");

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to take user input.");

        println!("You guess {guess}");

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,

            Err(_) => {
                println!("Entered value is not a number");
                continue;
            }
        };

        match guess.cmp(&random_number) {
            Ordering::Less => println!("Your guess is less than the correct number"),
            Ordering::Greater => println!("Your guess is greater than the correct number"),
            Ordering::Equal => {
                println!("You guess the correct number! You WIN.");
                break;
            }
        }
    }
}
