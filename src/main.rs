//OM
//
// Narayana Pandita, a Indian Mathematician, introduced magic board concept in his book
// GANITA KOUMUDI
// Turagagathi algorithm for odd X odd matrix
// SamputaVidhi algorithm for doubly-even X doubly-even matrix
// Vishamagarbha-Sutra alogorithm for singly-even X singly-even matrix

mod magic_board;
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Argument Parsing Error : Expects Only 1 Argument");
        return;
    }

    match args[1].as_str() {
        "magic_board" => {
            println!("Enter the Number: ");
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            let number: i32 = input.trim().parse().expect("Please enter a valid integer");
            if number <= 2 {
                eprintln!("Wrong Number input: Number should be greater than 2");
                return;
            }
            let board = magic_board::create_board(&number);
            match board {
                Ok(mut square) => {
                    magic_board::fill_board(&number, &mut square);
                    magic_board::print_board(&square);
                    println!(
                        "Is magic Board: {}",
                        magic_board::is_magic(&number, &square)
                    );
                }

                Err(err) => {
                    eprintln!("Input error: {}", err);
                }
            }
        }
        _ => println!("No Such Algorithms Exists"),
    }
}
