use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guessing game");
    println!("Guess the number!");

    let secret_number: u32 = rand::rng().random_range(1..=100);
    // println!("secret number: {}", secret_number);

    loop {
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("unable to read the line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };

        // println!("Guessed number: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too Small!"),
            Ordering::Equal => {
                println!();
                println!("You guessed it!");
                break;
            }
            Ordering::Greater => println!("Too Big!"),
        }
    }
}
