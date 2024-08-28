use std::{io, process::exit};
use std::num::IntErrorKind;

// Rust Implementation of CSC417 Language Interpreter by Neil Z. Bennett
// (C) 2024
// Special Thanks to "The Rust Programming Language" book
// (https://doc.rust-lang.org/book/)
// Additional thanks to Sammy Shea on Piazza for suggestion of using
// serde_json instead of json crate.

fn main() {
    let mut input_value = String::new();

    // Read value into input_value
    io::stdin()
        .read_line(&mut input_value)  // pass as mutable address
        .expect("Failed to read line (likely OS error)"); // error state

    // TODO: Read into JSON parser
    
    // For now, we're just reading into a 64-bit int
    let int_value: i64 = match input_value.trim().parse() {
        Ok(int) => int,
        Err(error) => {
            match error.kind() {
                // docs: https://doc.rust-lang.org/std/num/struct.ParseIntError.html
                // error guide: https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html
                IntErrorKind::InvalidDigit => {
                    eprintln!("Error: Not an integer"); // prints an error, see https://doc.rust-lang.org/book/ch12-06-writing-to-stderr-instead-of-stdout.html
                },
                IntErrorKind::NegOverflow => {
                    eprintln!("Error: Number out of bounds (exceeds negative limit)");
                },
                IntErrorKind::PosOverflow => {
                    eprintln!("Error: Number out of bounds (exceeds positive limit)");
                },
                _ => {  // using "_" as base case to not throw error
                    eprintln!("Unspecified error: {error}");
                }
            }
            exit(1); 
        }
    };

    // TODO: Print value if correct, else return error.
    println!("{int_value}");
}
