// ...existing code...
use rand::rng;
use std::io::stdin;
use rand::Rng;

fn main() {
    let arr: Vec<&str> = vec!["apple", "banana", "cherry", "date", "elderberry"];

    loop {
        let mut input = String::new();
        println!("Enter your guess: \n Hint: It's a fruit!");
        stdin().read_line(&mut input).expect("Data not read");

        // trim and lowercase the guess first
        let guess = input.trim().to_ascii_lowercase();

        let mut rng = rng();
        let random_index = rng.random_range(0..arr.len());
        let random_fruit = arr[random_index];

        if arr.contains(&guess.as_str()) && guess == random_fruit.to_ascii_lowercase() {
            println!("You guessed it right! The fruit is {}", random_fruit);
            break;
        } else {
            println!(
                "Wrong guess! Your guess is {}. The correct fruit was {}",
                guess, random_fruit
            );
        }
    }
}