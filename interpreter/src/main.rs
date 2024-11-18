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


// Flag to use Lexical Scoping
const USE_LEXICAL_SCOPE: bool = true;


#[derive(Clone)]  // the compiler suggested this and it worked
enum ExprResult {
    Int(i64),
    String(String),
    FunctionPointer(usize),  // TODO: point this to some other list of functions.
    Bool(bool),
    Lambda(Value, Value, HashMap<String, ExprResult>)  // Param list, Block that haven't ben eval'd yet, environment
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

fn mul(args: Vec<ExprResult>) -> ExprResult {
    let mut product: i64 = 1;
    for x in args.iter() {
        match x {
            ExprResult::Int(val) => product *= val,
            _ => {
                eprintln!("Error: mul() only takes integer parameters");
                exit(1)
            }
        } 
    }

    ExprResult::Int(product)
}

fn equals(args: Vec<ExprResult>) -> ExprResult {
    if args.len() != 2 {
        eprintln!("Error: = operator only takes 2 arguments");
        exit(1);
    }

    let expr0 = &args[0];
    let expr1 = &args[1];
    
    let result: ExprResult = match expr0 {
        ExprResult::Int(int0) => {
            match expr1 {
                ExprResult::Int(int1) => {
                    ExprResult::Bool(int0 == int1)  // this value propagates up all the match statements to put into "result"
                }
                _ => {
                    eprintln!("Error: incompatible types used for = function.");
                    exit(1);
                }
            }
        }
        _ => {
            eprintln!("Error: = only matches numbers");
            exit(1);
        }
    };
    return result
}

fn is_zero(args: Vec<ExprResult>) -> ExprResult {
    if args.len() != 1 {
        eprintln!("Error: = operator only takes 2 arguments");
        exit(1);
    }

    let expr0 = &args[0];
    
    let result: ExprResult = match expr0 {
        ExprResult::Int(int0) => {
            ExprResult::Bool(*int0 == 0)
        }
        _ => {
            eprintln!("Error: = only matches numbers");
            exit(1);
        }
    };
    return result
}

/**
 * Prints the expressions using their "to_string" method.
 * Puts spaces in between each term.
 */
fn print_expr(args: Vec<ExprResult>) -> ExprResult {
    for x in args.iter() {
        print!("{} ", expr_result_to_string(x.clone()));
    }
    println!(); // clear the row

    ExprResult::Bool(true) // throwaway value
}

/// Evaluation ///

fn eval_expression(json_value: &Value, 
                   environment: &mut HashMap<String, ExprResult>,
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

        // Identifier or Application (or others)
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
            else if object_value.contains_key("Lambda") {
                /*
                 * Lambda Function (Anonymous Function)
                 * For this, we need to handle parameter bindings (in a cloned env)
                 * and then pass that into a block to run on its own.
                 * This looks like:
                 * {"Lambda":[
                 *      {"Parameters": [
                 *          {"Identifier": "x"}, ...
                 *      ]},
                 *      {"Block": [<expr>, <expr>]}
                 * ]}
                 * 
                 * Lambda needs to be parsed into its own type. It should be evaluated as an expression.
                 * Application shoud be able to understand a Lambda as a function.
                 * 
                 * The process is as follows:
                 *  - Get the Params and Block
                 *  - Parse the identifiers, but don't attempt to lookup.
                 *  - Create bindings for the identifiers
                 */

                let lambda_array: Vec<Value> = match object_value.get("Lambda") {
                    Some(value) => match value.as_array() {
                        Some(arr) => arr.to_owned(),
                        None => {
                            eprintln!("Error: Lambda is not a JSON array from parser.");
                            exit(1);
                        }
                    }
                    None => {
                        eprintln!("Error: Lambda is no longer a Lambda. This should never happen.");
                        exit(1);
                    }
                };

                let param_array = &lambda_array[0];
                let block = &lambda_array[1];

                ExprResult::Lambda(param_array.clone(), block.clone(), environment.clone()) // clone the environment regardless
            }
            else if object_value.contains_key("Let") {
                /*
                 * Let Block
                 * Semantically identical to a one-parameter lambda expression that is immediately evaluated.
                 * 
                    {"Let": [
                        {"Identifier": "x"},
                        <expr to assign>,
                        {"Block": [<expr>, <expr>, ...]}
                    ]}
                 * 
                 * We approach this by building a lambda expression internally and immediately running it.
                 *  
                 */

                let let_array: Vec<Value> = match object_value.get("Let") {
                    Some(value) => match value.as_array() {
                        Some(arr) => arr.to_owned(),
                        None => {
                            eprintln!("Error: Let is not a JSON array from parser.");
                            exit(1);
                        }
                    }
                    None => {
                        eprintln!("Error: Let is no longer a Let. This should never happen.");
                        exit(1);
                    }
                };

                // TODO: Get the id and value to bind.

                // Get the identifier
                let identifier_object = &let_array[0];
                let identifier_string: String = match identifier_object.get("Identifier") {
                    Some(id) => match id.as_str() {
                        Some(string) => string.to_string(),
                        None => {
                            eprintln!("Error: Item in params list is not a string");
                            exit(1);
                        }
                    },
                    None => {
                        eprintln!("Error: Error parsing identifier (expected string identifier)");
                        exit(1);
                    }
                };
                
                 // go ahead and evaluate the RHS in current env.
                let right_hand_side = match eval_expression(&let_array[1], environment, functions) {
                    Ok(expr) => expr,
                    Err(_err) => {
                        eprintln!("Error: Cannot bind expression expression to {}", identifier_string); 
                        exit(1)
                    }
                };

                // get the block to eval later, but keep it aside for now.
                let block = &let_array[2];

                // Bind the single value.

                // TODO: Modify this for lexical scope.
                // Build a temporary set of bindings and bind the new value.
                let local_environment = &mut(environment.clone());
                local_environment.insert(identifier_string.clone(), right_hand_side );

                // Run the block on the new environment
                let block_result: ExprResult = eval_expression(&block, local_environment, functions)?;

                block_result
            }
            else if object_value.contains_key("Assignment") {
                /*
                 * Assignment Operation
                 * Takes the CURRENT environment and assigns values to it.
                 * Looks like:
                    {"Assignment": [
                        {"Identifier": "x"},
                        <right_hand_side expr>
                    ]}
                 */

                // TODO: 
                // - Get the location that the identifier references
                //     - Error out if the identifier is not found.
                //     - Honestly this could mirror the identifier lookup.
                // - Once we find an identifier and its LOCATION (not value), overwrite. 

                // Get the array
                let assign_array: Vec<Value> = match object_value.get("Assignment") {
                    Some(value) => match value.as_array() {
                        Some(arr) => arr.to_owned(),
                        None => {
                            eprintln!("Error: Assignment is not a JSON array from parser.");
                            exit(1);
                        }
                    }
                    None => {
                        eprintln!("Error: Assignment is no longer an Assignment. This should never happen.");
                        exit(1);
                    }
                };

                // First attempt to make sure the identifier is of proper string-like form.
                // Get the identifier
                let identifier_object = &assign_array[0];
                let identifier_string: String = match identifier_object.get("Identifier") {
                    Some(id) => match id.as_str() {
                        Some(string) => string.to_string(),
                        None => {
                            eprintln!("Error: Item in params list is not a string");
                            exit(1);
                        }
                    },
                    None => {
                        eprintln!("Error: Error parsing identifier (expected string identifier)");
                        exit(1);
                    }
                };

                // Next, make sure identifier exists in the current environment.
                let current_identifier_value: ExprResult = match environment.get(&identifier_string) {
                    Some(value) => value.clone(),  // feels wrong but ok
                    None => {
                        eprintln!("Error: Cannot assign '{identifier_string}' -- not defined in scope. Did you mean to use 'let'?");
                        exit(1);
                    }
                };

                // Next, evaluate the value of RHS
                // go ahead and evaluate the RHS in current env.
                let right_hand_side = match eval_expression(&assign_array[1], environment, functions) {
                    Ok(expr) => expr,
                    Err(_err) => {
                        eprintln!("Error: Cannot bind expression expression to {}", identifier_string); 
                        exit(1)
                    }
                };

                // Overwrite value:
                let ref_environment: &mut HashMap<std::string::String, ExprResult> = environment;
                ref_environment.insert(identifier_string.clone(), right_hand_side );

                current_identifier_value


            }
            else if object_value.contains_key("Block") {
                // Block of code.
                // A list of individual expressions to execute.
                // Looks like {"Block": [<expr>, <expr>]}
                // Returns the last value of the block, but executes all of them sequentially
                let expression_array: Vec<Value> = match object_value.get("Block") {
                    Some(value) => match value.as_array() {
                        Some(arr) => arr.to_owned(),
                        None => {
                            eprintln!("Error: Block is not a JSON array from parser.");
                            exit(1);
                        }
                    }
                    None => {
                        eprintln!("Error: Block is no longer a Block. This should never happen.");
                        exit(1);
                    }
                };

                // Go expression by expression
                let size = expression_array.len();
                if size > 0 {
                    for i in 0..size-1 {
                        // throwaway these values.
                        let _ = eval_expression(&expression_array[i], environment, functions);
                    }

                    // Return the final call.
                    match eval_expression(&expression_array[size-1], environment, functions) {
                        Ok(result) => result,
                        Err(err) => {
                            eprintln!("Error occured while handling block: {err}");
                            exit(1);
                        }
                    }
                } else {
                    ExprResult::Bool(false) // Return a default value of false
                }
            }
            else if object_value.contains_key("Cond") {
                // Conditional statement. Looks like:
                // "Cond":
                // [{"Clause": [
                //      <expr>, // condition
                //      <expr>  // consequent
                // ]}]

                let clause_array: Vec<Value> = match object_value.get("Cond") {
                    Some(value) => match value.as_array() {
                        Some(arr) => arr.to_owned(),
                        None => {
                            eprintln!("Error: Conditional is not a JSON array from parser.");
                            exit(1);
                        }
                    }
                    None => {
                        eprintln!("Error: Cond is no longer an Cond. This should never happen.");
                        exit(1);
                    }
                };

                // Now we have an array of the clauses
                // We need to go down the list, check the condition, and if it evaluates to true, THEN run the consequent
                // If we do not find a passing condition by the end of the list, return false.

                // Set a default result value of false just in case no test passes
                let mut cond_result:ExprResult = ExprResult::Bool(false);

                // Go through each test
                let mut test_passed = false;
                let size = clause_array.len();
                let mut i = 0;
                while !test_passed && i < size {
                    let current_clause = &clause_array[i];

                    // Get the test and consequent array
                    let test_consequent_array = match current_clause.get("Clause") {
                        Some(arr) => arr.to_owned(),
                        None => {
                            eprintln!("Error: Cond Clause is malformed");
                            exit(1);
                        }
                    };

                    // we test element 0 to do the TEST part only.
                    // also we use a ? to skip the Some/None check (we only proceed on Some)
                    let test_expression = eval_expression(&test_consequent_array[0], environment, functions)?;
                    match test_expression {
                        ExprResult::Bool(bool_val) => {
                            test_passed = bool_val;

                            // If the test passed, run the consequent and store the result.
                            if test_passed {
                                cond_result = match eval_expression(&test_consequent_array[1], environment, functions) {
                                    Ok(value) => value,
                                    Err(_) => {
                                        eprintln!("Error: Consequent did not return anything.");
                                        exit(1);
                                    }
                                };
                            }
                        },
                        _ => {
                            eprintln!("Error: test in conditional evaluated to {} which is not a boolean", expr_result_to_string(test_expression));
                            exit(1);
                        }
                    }

                    i += 1; // cannot forget to increment
                }


                cond_result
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

                // Determine the function by calling eval_expr. Return should be of type FunctionPointer or Lambda
                // We make the potentially unsafe assumption that application array SHOULD have something in it.
                // This function_result is what we return after all evaluation.
                let function_result: ExprResult = match eval_expression(&application_array[0], environment, functions)? {
                    ExprResult::FunctionPointer(function_pointer) => {
                        // Case for Built-in Functions
                                
                        // - Split first part, take that as FunctionPointer
                        // - Take rest, add to new Vec, pass as params of function (if function exists [which it should])

                        // Find the function to call.
                        let function = match functions.get(function_pointer) {
                            Some(func) => func,
                            None => {
                                eprintln!("Error: function not defined"); // can we make this better
                                exit(1);
                            }
                        };

                        // Pass the function + args
                        // All functions should take as parameters "ExprResult". Functions can probably determine if they have the wrong type
                        let built_in_result: ExprResult = function(arg_list);

                        // Build and return result to the match statement
                        built_in_result
                    },
                    ExprResult::Lambda(params, block, lambda_env) => {
                        // Bind variables from params to a scoped environment 
                        // That is, take the identifiers from "Parameters", match them to values passed in at end of "Application",
                        //  and make a new copy of the environment for this scope. It will overwrite anything it needs to for shadowing.
                        // Then, we apply this local scope to the given "Block", which we pass to be processed directly.
                        // eval_expression already knows how to handle Blocks.

                        // First, get all the names of variables we need from params list
                        let params_identifier_array: Vec<Value> = match params.get("Parameters").unwrap().as_array() {
                            Some(value) => value.to_owned(),
                            None => {
                                eprintln!("Error: Error parsing params list for lambda declaration.");
                                exit(1);
                            }
                        };

                        // Convert the Identifiers to strings
                        let mut params_strings_array: Vec<String> = Vec::new();
                        for param_identifier in params_identifier_array.iter() { 
                            let param_string: String = match param_identifier.get("Identifier") {
                                Some(id) => match id.as_str() {
                                    Some(string) => string.to_string(),
                                    None => {
                                        eprintln!("Error: Item in params list is not a string");
                                        exit(1);
                                    }
                                },
                                None => {
                                    eprintln!("Error: Error parsing params list (params are not identifers)");
                                    exit(1);
                                }
                            };

                            params_strings_array.push(param_string);
                        }


                        // Now, iterating through all the strings, make bindings!

                        // First, make sure our arg list even matches our param list size
                        if params_strings_array.len() != arg_list.len() {
                            eprintln!("Error: Function expects {} arguments, {} were passed in.", params_strings_array.len(), arg_list.len());
                        }

                        // Build a temporary set of bindings
                        let mut local_environment;
                        if USE_LEXICAL_SCOPE {
                            local_environment = lambda_env.clone(); // make sure we clone to not overwrite!
                        } 
                        else {
                            // dynamic scope (classic method)
                            local_environment = environment.clone();
                        }
                        // local_environment.insert(String::from("x"), ExprResult::Int(100));  // this overwrites :)
                        
                        // stole zip() from python
                        for (param, arg) in params_strings_array.iter().zip(arg_list.iter()) {
                            local_environment.insert(param.clone(), arg.clone() );
                        }

                        // Run the block on the new environment
                        let lambda_result: ExprResult = eval_expression(&block, &mut(local_environment), functions)?;

                        lambda_result
                    },
                    _ => {
                        eprintln!("Error: Application can only be applied to built-ins or lambdas.");
                        exit(1);
                    }
                };

                function_result
            }
            else {
                eprintln!("Error: Parsed object not recognized by interpreter");
                exit(1);
            }
        }
        _ => todo!() // TODO: Fill in other patterns
    };
    

    Ok(result) // some sort of clone method to get reference, not really sure how it works, seen: https://doc.rust-lang.org/std/borrow/trait.ToOwned.html
}

// Display
fn expr_result_to_string(expr_result: ExprResult) -> String {
    match expr_result {
        ExprResult::Int(int) => format!("{int}"),
        ExprResult::String(string) => format!("{string}"),
        ExprResult::FunctionPointer(index) => format!("(built-in function at index {index})"),
        ExprResult::Bool(bool_value) => format!("{bool_value}"),
        ExprResult::Lambda(_params, block, _lambda_env) => format!("(lambda expression at {:p})", &block)
    }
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
    environment.insert(String::from("mul"), ExprResult::FunctionPointer(2));
    environment.insert(String::from("true"), ExprResult::Bool(true));
    environment.insert(String::from("false"), ExprResult::Bool(false));
    environment.insert(String::from("equal?"), ExprResult::FunctionPointer(3));
    environment.insert(String::from("print"), ExprResult::FunctionPointer(4));
    environment.insert(String::from("zero?"), ExprResult::FunctionPointer(5));

    // Functions List
    // Lots of types to ensure this works nicely.
    let mut functions: Vec<fn(Vec<ExprResult>) -> ExprResult> = Vec::new();
    functions.push(add);
    functions.push(sub);
    functions.push(mul);
    functions.push(equals);
    functions.push(print_expr);
    functions.push(is_zero);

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
    let expression: ExprResult = match eval_expression(&json_value, &mut(environment), &functions) {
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
    println!("{}", expr_result_to_string(expression));
}
