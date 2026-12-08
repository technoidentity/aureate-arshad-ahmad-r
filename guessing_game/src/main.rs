use rand::RngExt;
use std::io;

fn main() {
    // Generate a random number from 1 to 10, including both.
    let secret_number = rand::rng().random_range(1..=10);
    let max_attempts = 5;

    println!("🎮 Welcome to the guessing game!");
    println!("Guess a number between 1 and 10.");
    println!("You have {max_attempts} attempts.\n");

    for attempt in 1..=max_attempts {
        println!("Attempt {attempt}/{max_attempts}: Enter your guess:");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let guess: u32 = match input.trim().parse() {
            Ok(number) => number,
            Err(_) => {
                println!("Please enter a valid number.\n");
                continue;
            }
        };

        if guess == secret_number {
            println!("🎉 Correct! You guessed the number.");
            return;
        } else if guess < secret_number {
            println!("Too low! Try a higher number.\n");
        } else {
            println!("Too high! Try a lower number.\n");
        }
    }

    println!("Game over! The secret number was {secret_number}.");
}
