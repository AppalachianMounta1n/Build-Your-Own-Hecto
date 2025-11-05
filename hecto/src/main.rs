use std::io::{self, Read}; //for std input
use crossterm::terminal::enable_raw_mode; //for raw mode
use crossterm::terminal::disable_raw_mode; //for disabling raw mode

fn main() {
    enable_raw_mode().unwrap(); //enable raw mode for terminal input

    for i in io::stdin().bytes() { //for each byte of input,set each to i and perform tasks
        match i { //match each byte to perform barebones error handling
            Ok(i) => {
                let x = i as char; //convert the byte to a character

                if x.is_control() { //if the character is an ASCII control character
                    println!(" as Binary: {0:08b}, ASCI: {0:#03}\r", i); //print the binary and ascii
                } else {
                    println!(" as Binary: {0:08b}, ASCI: {0:#03}, Character: {1:#?}\r", i, x); //print the binary, ascii, and character
                }

                if i == 'q' as u8 || x == '\x03'{ //if byte is q or Ctrl+C
                    break; //exit program
                }

                print!("{}", x); //print the character, no newlines
            }
            Err(err) => println!("Error: {}", err)
        }
    }

    disable_raw_mode().unwrap(); //disable raw mode when program ends
}