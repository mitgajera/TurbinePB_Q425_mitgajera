use std::io;
use rand::Rng;

fn main() {
    let secret = rand::thread_rng().gen_range(1..101);
    println!("Guess the number!");

    let mut guess = String::new();
    io::stdin().read_line(&mut guess).expect("Failed to read");
    println!("You guessed: {}", guess.trim());
}
