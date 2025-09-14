use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main()
{
    
    let screte_number = rand::thread_rng().gen_range(1..=100);
    println!("The screte number is {}", screte_number);


    loop {
        
    
    let mut guess = String::new();
    println!("Guess the number");
    println!("Enter a number: ");
    io::stdin()
    .read_line(&mut guess)
    .expect("Failde to read line");

    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => continue,
    };

    match guess.cmp(&screte_number) {
        Ordering::Less => println!("To small"),
        Ordering::Greater => println!("To large"),
        Ordering::Equal => {
            println!("Yopu win");
            break;
            }
        }
    }
    
}