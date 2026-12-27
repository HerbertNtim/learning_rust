use std::io;

fn main() {
    println!("Guess a number!");

    println!("Enter your guess number.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess).expect("Failed to read line");

    println!("You guessed: {guess}");

    println!("Checking sum");
    let x = 5;
    let y = 10;

    println!("x = {x} and y + 2 = {}", y + 2)
}
