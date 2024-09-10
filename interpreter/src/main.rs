use std::string::String;
use std::{io, process::exit};
use serde_json::{Result, Value};
use std::collections::HashMap;

// Rust Implementation of CSC417 Language Interpreter by Neil Z. Bennett
// (C) 2024
// Special Thanks to "The Rust Programming Language" book
// (https://doc.rust-lang.org/book/)
// Additional thanks to Sammy Shea on Piazza for suggestion of using
// serde_json instead of json crate.


// Source: https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html
// This enum is used to hold the result of a expression's evaluation.
enum ExprResult {
    Int(i64),
    String(String)
}


fn eval_expression(json_value: Value, environment: HashMap<String, i64>) -> Result<ExprResult> {
    let result: ExprResult = match json_value {
        // Docs for Values: 
        Value::Number(number_value) => {
            // Read JSON number into a 64-bit int
            let int_value: i64 = match number_value.as_i64() {
                Some(int) => int,
                None => {
                    // we assume the parser catches floats, non-ints, and e-notations (i.e. 1e2).
                    eprintln!("Error: integer out of bounds");
                    exit(1); 
                }
            };
            ExprResult::Int(int_value)
        },

        // TODO: Do we keep the below in quotes?
        Value::String(string_value) => ExprResult::String(string_value), // format!("\"{string_value}\""), // format using https://doc.rust-lang.org/std/macro.format.html
        Value::Object(object_value) => {
            // Docs: https://docs.rs/serde_json/latest/serde_json/struct.Map.html
            // Differentiate between function application and identifier lookup.
            if object_value.contains_key("Identifier") {
                // First attempt to make sure the identifier is of proper string-like form.
                let identifier_name: String = match object_value.get("Identifier") {
                    Some(value) => match value.as_str() {
                        Some(string) => string.to_string(),
                        None => {
                            eprintln!("Error: Identifier is not a JSON string from parser.");
                            exit(1);
                        }
                    },
                    None => {
                        eprintln!("Error: Identifier is no longer an identifier. This should never happen.");
                        exit(1);
                    }
                };

                // Next, make sure identifier exists in the current environment.
                let identifier_value: i64 = match environment.get(&identifier_name) {
                    Some(value) => *value,
                    None => {
                        eprintln!("Error: Identifier '{identifier_name}' not defined in scope.");
                        exit(1);
                    }
                };

                // If we made it here, we have our value. Return that.
                ExprResult::Int(identifier_value)
            }
            else if object_value.contains_key("Application") {
                todo!("Functions not yet handled!");
            }
            else {
                eprintln!("Error: Bad parsed object (Should be Identifier or Application)");
                exit(1);
            }
        }
        _ => todo!() // TODO: Fill in other patterns
    };
    

    Ok(result) // some sort of clone method to get reference, not really sure how it works, seen: https://doc.rust-lang.org/std/borrow/trait.ToOwned.html
}

fn main() {

    // https://doc.rust-lang.org/book/ch08-03-hash-maps.html
    // Environment
    let mut environment: HashMap<String, i64> = HashMap::new();
    environment.insert(String::from("x"), 10);
    environment.insert(String::from("v"), 5);
    environment.insert(String::from("i"), 1);
    // TODO: change type

    // Read value into input_value
    let mut input_value = String::new();
    io::stdin()
        .read_line(&mut input_value)  // pass as mutable address
        .expect("Failed to read line (likely OS error)"); // error state


    // Read into JSON parser and get value into json_value
    let json_value: Value = match serde_json::from_str(&input_value) {
        Ok(json) => json,
        Err(_) => exit(1) // syntax error, don't do anything.
    }; 


    // Parse the expression
    let expression: ExprResult = match eval_expression(json_value, environment) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("Error: Something went wrong during parsing: {err}");
            exit(1);
        }
    };

    // Print value in type-specific "toString"
    // TODO: Investigate std::format::display so that we can just call !println on the enum itself
    // Possible source? https://stackoverflow.com/questions/43113790
    match expression {
        ExprResult::Int(int) => println!("{int}"),
        ExprResult::String(string) => println!("\"{string}\"")
    };
}
