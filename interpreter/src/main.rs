use std::string::String;
use std::{io, process::exit};
use serde_json::{Result, Value};
use std::collections::HashMap;
use std::vec::Vec;

// Rust Implementation of CSC417 Language Interpreter by Neil Z. Bennett
// (C) 2024
//
// Special Thanks to "The Rust Programming Language" book
// (https://doc.rust-lang.org/book/)
// Additional thanks to Sammy Shea on Piazza for suggestion of using
// serde_json instead of json crate.
//
// Additional special thanks to the Rust compiler for solving a lot of my 
// code issues without looking things up! That's really cool!

// Source: https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html
// This enum is used to hold the result of a expression's evaluation.
#[derive(Clone)]  // the compiler suggested this and it worked
enum ExprResult {
    Int(i64),
    String(String),
    FunctionPointer(usize)  // TODO: point this to some other list of functions.
}


/// Built-in functions // 
// Referencing: https://doc.rust-lang.org/rust-by-example/std/vec.html for handling Vecs.

fn add(args: Vec<ExprResult>) -> ExprResult {
    let mut sum: i64 = 0;
    for x in args.iter() {
        match x {
            ExprResult::Int(val) => sum += val,
            _ => {
                eprintln!("Error: add() only takes integer parameters");
                exit(1)
            }
        } 
    }

    ExprResult::Int(sum)
}

fn sub(args: Vec<ExprResult>) -> ExprResult {
    // Get the first index
    let mut total: i64 = match args.get(0) {
        Some(expr) => match expr {
            ExprResult::Int(val) => val.to_owned(),  // copy of the value
            _ => {
                eprintln!("Error: sub() only takes integer parameters");
                exit(1)
            }
        } ,
        None => {
            eprintln!("Error: sub() requires at least 2 args.");
            exit(1)
        }
    };

    // Iterate over the rest
    // https://stackoverflow.com/a/78426740
    let size = args.len();
    for i in 1..size {
        match args[i] {
            ExprResult::Int(val) => total -= val,
            _ => {
                eprintln!("Error: sub() only takes integer parameters");
                exit(1)
            }
        } 
    }

    ExprResult::Int(total)
}

/// Evaluation ///

fn eval_expression(json_value: &Value, 
                   environment: &HashMap<String, ExprResult>,
                   functions: &Vec<fn(Vec<ExprResult>) -> ExprResult>) -> Result<ExprResult> {
    let result: ExprResult = match json_value {
        // Docs for Values: https://docs.rs/serde_json/latest/serde_json/value/enum.Value.html

        // Integers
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

        // String
        Value::String(string_value) => ExprResult::String(string_value.to_owned()),

        // Identifier or Application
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
                let identifier_value: ExprResult = match environment.get(&identifier_name) {
                    Some(value) => value.clone(),  // feels wrong but ok
                    None => {
                        eprintln!("Error: Identifier '{identifier_name}' not defined in scope.");
                        exit(1);
                    }
                };
                identifier_value
            }
            else if object_value.contains_key("Application") {
                // Value of "Application" Key should thus be of type Value::Array(Vec<Value>)
                let application_array: Vec<Value> = match object_value.get("Application") {
                    Some(value) => match value.as_array() {
                        Some(arr) => arr.to_owned(),
                        None => {
                            eprintln!("Error: Application is not a JSON array from parser.");
                            exit(1);
                        }
                    },
                    None => {
                        eprintln!("Error: Application is no longer an Application. This should never happen.");
                        exit(1);
                    }
                };

                // TODO
                // - Split first part, take that as FunctionPointer
                // - Take rest, add to new Vec, pass as params of function (if function exists [which it should])

                // Determine the function by calling eval_expr. Return should be of type FunctionPointer
                // We make the potentially unsafe assumption that application array SHOULD have something in it.
                let function_pointer = match eval_expression(&application_array[0], environment, functions)? {
                    ExprResult::FunctionPointer(fn_index) => fn_index,
                    _ => {
                        eprintln!("Error: Application is not a JSON array from parser.");
                        exit(1);
                    }
                };

                // Find the function to call.
                let function = match functions.get(function_pointer) {
                    Some(func) => func,
                    None => {
                        eprintln!("Error: function not defined"); // can we make this better
                        exit(1);
                    }
                };

                // Build list of arguments
                // If arguments are not yet evaluated (they shouldnt be), recurively call eval_expression
                let mut arg_list: Vec<ExprResult> = Vec::new();

                let size = application_array.len();
                for i in 1..size {
                    match eval_expression(&application_array[i], environment, functions) {
                        Ok(expr) => arg_list.push(expr),
                        Err(err) => {
                            eprintln!("Error: {err}"); // can we make it say function name
                            exit(1)
                        }
                    } 
                }

                // Pass the function + args
                // All functions should take as parameters "ExprResult". Functions can probably determine if they have the wrong type
                let function_result: ExprResult = function(arg_list);

                // Build and return result to the match statement
                function_result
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

/// Main Code ///

fn main() {

    // https://doc.rust-lang.org/book/ch08-03-hash-maps.html
    // Environment
    let mut environment: HashMap<String, ExprResult> = HashMap::new();
    environment.insert(String::from("x"), ExprResult::Int(10));
    environment.insert(String::from("v"), ExprResult::Int(5));
    environment.insert(String::from("i"), ExprResult::Int(1));
    environment.insert(String::from("add"), ExprResult::FunctionPointer(0));
    environment.insert(String::from("sub"), ExprResult::FunctionPointer(1));

    // Functions List
    // Lots of types to ensure this works nicely.
    let mut functions: Vec<fn(Vec<ExprResult>) -> ExprResult> = Vec::new();
    functions.push(add);
    functions.push(sub);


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
    let expression: ExprResult = match eval_expression(&json_value, &environment, &functions) {
        Ok(value) => value,
        Err(err) => {
            eprintln!("Error: Something went wrong during parsing: {err}");
            exit(1);
        }
    };

    // Print value in type-specific "toString"
    // TODO: Investigate std::format::display so that we can just call !println on the enum itself
    // Possible source? https://stackoverflow.com/questions/43113790
    // could format using https://doc.rust-lang.org/std/macro.format.html
    match expression {
        ExprResult::Int(int) => println!("{int}"),
        ExprResult::String(string) => println!("\"{string}\""),
        ExprResult::FunctionPointer(index) => println!("(built-in function at index {index})")
    };
}
