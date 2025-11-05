use std::io::{self, Read}; //for std input

fn main() {
    for i in io::stdin().bytes() { //for each byte of input,set each to i and perform tasks
        let x = i.unwrap() as char; //convert byte to char, panic and stop if there is a problem

        if x == 'q' {
            break; //if the byte is 'q', stop the program
        }

        println!("{}", x); //print the character read in
    }
}