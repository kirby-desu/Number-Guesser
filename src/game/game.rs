use rand::{self, RngExt};
use std::io::{self, Write};

use owo_colors::{self, OwoColorize};

pub fn game_start()
{
    println!("{0}", "\u{00A9} Copyright 2026 WoW64 Entertainment. All rights reserved.\n".white().bold().underline());
    println!("{0}", "Number Guesser, the game!\nYou need to guess a number from 0 to 100!\n".blue());
    game_loop();
}

fn game_loop()
{
    let number_to_guess = rand::rng().random_range(0..=100);
    let mut buff = String::new();

    loop // Eternal loop, `break` is required here
    {
        buff.clear();

        // Input //
        print!("Type Number: ");
        io::stdout().flush().expect("Unable to flush!");
        io::stdin()
            .read_line(&mut buff)
            .expect("Unable to read a line!");
        // END //
        
        match buff.as_str().trim().parse::<i32>()
        {
            Ok(value) => {
                if value > number_to_guess
                {
                    println!("{0}", "Your number is too high!\n".red());
                    continue;
                }
                else if value < number_to_guess
                {
                    println!("{0}", "Your number is too low!\n".red());
                    continue;
                }
                else
                {
                    println!("{0}: {1}\n", "You won! The number was".green().bold(), number_to_guess.white().bold());
                    
                    // Pause after break //
                    print!("{0}", "Press ENTER to exit: ".white().bold());
                    io::stdout().flush().expect("Unable to flush!");
                    io::stdin()
                        .read_line(&mut buff)
                        .expect("Couldn't to read a line!");
                    // End //

                    break;
                }
            },
            Err(_) => { println!("{0}\n", "Hey! It's not a number, isn't it?".red().bold()); continue; },
        }
    }
}