use rand::{self, RngExt};
use std::io::{self, Write};

pub fn game_start()
{
    game_loop();
}

fn game_loop()
{
    let number_to_guess = rand::rng().random_range(0..=100);
    let mut buff = String::new();

    loop
    {
        buff.clear();

        print!("Type Number: ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut buff)
            .expect("Couldn't to read a line!");

        match buff.as_str().trim().parse::<i32>()
        {
            Ok(value) => {
                if value > number_to_guess
                {
                    println!("Your number is too high!\n");
                    continue;
                }
                else if value < number_to_guess
                {
                    println!("Your number is too low!\n");
                    continue;
                }
                else
                {
                    println!("You're won! The number was: {0}", number_to_guess);

                    println!("Press ENTER to close the game!");
                    io::stdin()
                        .read_line(&mut buff)
                        .expect("Couldn't to read a line!");
                    
                    break;
                }
            },
            Err(error) => { println!("{0}!\n", error); continue; },
        }
    }
}