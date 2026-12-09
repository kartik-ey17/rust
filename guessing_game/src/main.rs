use std::io;
use std::cmp::Ordering;
use rand::RngExt;

fn main() {
    loop{
        let mut rng = rand::rng();
        let secret_num: u32 = rng.random_range(1..=100);
        let mut attempts = 0;
        loop {
            println!("Guess a number between 1-100");
            let mut guess = String::new();
            io::stdin()
                .read_line(&mut guess)
                .expect("Failed to read input");
            
            let guessed = guess.trim().parse::<u32>();
            match guessed {
                Ok(value) => {
                    if value < 1 || value > 100 {
                        println!("Enter a number between 1 and 100 only.");
                        continue;
                    }
                    attempts += 1;
                    match value.cmp(&secret_num) {
                        Ordering::Less => println!("Too small!"),
                        Ordering::Greater => println!("Too big!"),
                        Ordering::Equal => {
                            println!("You guessed correctly.");
                            println!("Attempts - {attempts}");
                            break;
                        },
                    }
                },
                Err(_) => println!("Invalid input."),
            }
        };
        println!("If you wish to continue , press 1.\nIf you wish to quit , press any key.");
        let mut cont = String::new();
        io::stdin()
            .read_line(&mut cont)
            .expect("Failed to read input");
        
        let choice = cont.trim().parse::<u8>();

        match choice {
            Ok(value) => {
                if value != 1 {
                    println!("Quitting.");
                    break;
                }

                if value == 1 {
                    println!("Restarting...");
                    continue;
                }
            },

            Err(_) => {
                println!("Quitting.");
                break;
            },
        }
    };
}