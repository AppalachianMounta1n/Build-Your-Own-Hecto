use std::io::{self, Read}; //for std input
use crossterm::terminal::enable_raw_mode; //for raw mode
use crossterm::terminal::disable_raw_mode; //for disabling raw mode

fn main() {
    enable_raw_mode().unwrap(); //enable raw mode for terminal input

    for i in io::stdin().bytes() { //for each byte of input,set each to i and perform tasks
        let x = i.unwrap(); //unwrap the byte from the input
        let c = x as char; //convert the byte to a character

        if c.is_control() { //if the character is a control character
            println!(" as Binary: {0:08b}, ASCI: {0:#03}\r", x); //print the binary and ascii
        } else {
            println!(" as Binary: {0:08b}, ASCI: {0:#03}, Character: {1:#?}\r", x, c); //print the binary, ascii, and character
        }

        if x == 'q' as u8 { //if byte is q
            disable_raw_mode().unwrap(); //disable raw mode
            break; //exit program
        }

        print!("{}", c); //print the character, no newlines
    }
}