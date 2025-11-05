use std::io::{self, Read}; //for std input
use crossterm::terminal::enable_raw_mode; //for raw mode
use crossterm::terminal::disable_raw_mode; //for disabling raw mode

fn main() {
    enable_raw_mode().unwrap(); //enable raw mode for terminal input

    for i in io::stdin().bytes() { //for each byte of input,set each to i and perform tasks
        let x = i.unwrap(); //unwrap the byte from the input

        if x == 'q' as u8 { //if byte is q
            disable_raw_mode().unwrap(); //disable raw mode
            break; //exit program
         }

        print!("{}", x as char); //print the byte as a character, no newlines
    }
}