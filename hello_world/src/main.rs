// hello world

use std::io;

fn main() {
    // print
    println!("Hello world!");

    // variables
    let number1 = 1;
    let number2 = 2;

    let age1 = 16;
    let age2 = 18;

    loop {
        println!("\n--- Menu ---");
        println!("1: Add numbers");
        println!("2: For loop");
        println!("3: Age check");
        println!("0: Exit");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        // switch = match in rust
        match input.trim() {
            // printing and adding numbers
            "1" => println!("{}", number1 + number2),
            "2" => {
                for _ in 1..5 {
                    println!("This is a for loop!");
                }
            }
            "3" => {
                if age1 > 17 && age2 > 17 {
                    println!("Both are allowed in!");
                } else {
                    println!("Not allowed in!");
                }
            }
            "0" => {
                println!("Bye!");
                break;
            }
            _ => println!("Invalid input, please enter 0-3."),
        }
    }
}
