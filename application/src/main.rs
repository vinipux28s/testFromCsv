use once_cell::sync::Lazy;
use std::sync::Mutex;

mod settings;
mod parser;
mod line;
mod condition;
mod utils;


use std::process::{exit, Command};
use std::fs::File;
use std::io::{self, Write};
use crossterm::{execute, terminal::{Clear, ClearType}};
use std::string::ToString;
use crate::parser::{parse_csv, parse_html};
use crate::condition::{tokenize};

/*
--test - to run real-time test
-f - from column
-t - to column
-A - amount
-I - input file
-O output file
--set_default_input - set default input file
--set_default_output - set default output file
--settings - show settings
--where - set conditions whether line should be included
--test - to run real-time test
*/

//static ENV_ARGS: &Vec<String> = &std::env::args().collect();
static CACHE_FILE_NAME: &str = "cache.txt";
static FIELDS: Lazy<Mutex<Vec<String>>> = Lazy::new(|| Mutex::new(vec![]));



fn parse_args() -> Option<Vec<String>>{

    let mut settings = settings::Settings::new();

    let env_args: Vec<String> = std::env::args().collect();


    let mut args: Vec<String> = vec![
        "WORD".to_string(),
        "TRANSLATION".to_string(),
        "10".to_string(),
        (&settings.default_input_file).to_string(),
        (&settings.default_output_file).to_string(),
        "0".to_string(), // false
        "".to_string() // conditions
    ];

    for i in 0..env_args.len() {
        match env_args[i].as_str() {
            "--help" => {
                println!("
        -f - from column
        -t - to column
        -A - amount
        -I - input file
        -O output file
        --set_default_input - set default input file
        --set_default_output - set default output file
        --settings - show settings
        --where - set conditions whether line should be included
        --test - to run real-time test

        Example:
        1. [binary name] -I data.html -O test.txt -f WORD -t TRANSLATION -A 10 --where \"WORD = hello\"
        2. [binary name] -A * --where \"(field *= hello || translation |= hello) && !(WORD = hello)\" --test
        \n");
                return None;
            }
            "-f" => args[0] = env_args[i + 1].clone(),
            "-t" => args[1] = env_args[i + 1].clone(),
            "-A" => args[2] = env_args[i + 1].clone(),
            "-I" => args[3] = env_args[i + 1].clone(),
            "-O" => args[4] = env_args[i + 1].clone(),
            "--set_default_input" => {
                settings.set_default_input(env_args[i + 1].as_str());
                settings.save(CACHE_FILE_NAME);
                return None;
            }
            "--set_default_output" => {
                settings.set_default_output(env_args[i + 1].as_str());
                settings.save(CACHE_FILE_NAME);
                return None;
            }
            "--settings" => {
                println!("{}", settings);
                return None;
            }
            "--test" => args[5] = "1".to_string(),
            "--where" => args[6] = env_args[i + 1].clone(),
            _ => {}
        }

    }

    Some(args)
}


fn get_data_from_file(file_path: &str) -> Option<String> {
    let data:String = match std::fs::read_to_string(file_path) {
        Ok(result) => { //check if successful
            result
        }
        Err(_) => {
            println!("ERROR: No file '{}' found.", file_path); // message when input file was not found
            return None
        }
    };

    Some(data)
}



fn create_test_text(data: &Vec<(String, String)>) -> String {
    let mut output_string:String = "---------TEST FROM CSV-------\n\n\n\n\n".to_string();  //string, which contains value which should be written to output file
    let mut test_string: String = "".to_string(); // string with test( 1. value - )
    let mut answers_string: String = "".to_string(); //strings, which contains value which should be written to answers part

    for i in 0..data.len(){
        test_string += &*format!("{}. {} - \n", i + 1, data[i].0);
        answers_string += &*format!("{}. {} - {}\n", i + 1, data[i].0, data[i].1);
    }


    output_string += &test_string;
    for _i in 0..20 { output_string += "\n"; }
    output_string += &answers_string;
    for _i in 0..5 { output_string += "\n"; }

    //add a footer
    output_string += "---------TEST FROM CSV-------\n";
    output_string += "created by viniwell28 on github\n";


    output_string
}



fn write_to_file(file_name: &str, data: &str){
    //write to output file
    let mut output_file:File;
    match File::create(file_name) {
        Ok(result) => {
            output_file = result;
        }
        Err(_) => {
            println!("ERROR: Failed to open {}\n", file_name);
            return;
        }
    }

    match output_file.write_all(data.as_bytes()) {
        Ok(_) => {},
        Err(_) => {
            println!("ERROR: Failed to write to {}\n", file_name);
        }
    }
}



fn clear_terminal() {
    execute!(io::stdout(), Clear(ClearType::All)).expect("ERROR: Failed to clear terminal\n");
    print!("\x1B[1;1H");
}


fn main() {
    let args: Vec<String>;
    if let Some(result) = parse_args() {
        args = result;
    } else { return; }


    let mut condition_tokens = tokenize(args[6].as_str());


    let data:String;
    if let Some(result) = get_data_from_file(args[3].as_str()) {
        data = result;
    } else { return; }


    let parsed_data: Vec<(String, String)>;
    if args[3].ends_with(".csv") {
        match parse_csv(&data, &args[0], &args[1], &args[2]){
            Ok(result) => { parsed_data = result },
            Err(e) => {
                println!("{}", e);
                exit(1);
            }
        }
    } else if args[3].ends_with(".html") {
        match parse_html(&data, &args[0], &args[1], &args[2], &mut condition_tokens){
            Ok(result) => { parsed_data = result },
            Err(e) => {
                println!("{}", e);
                exit(1);
            }
        }
    } else {
        println!("ERROR: Unsupported file format\n");
        exit(1);
    }


    if args[5] == "0" {
        let output_string:String = create_test_text(&parsed_data);
        write_to_file(&args[4], &output_string);

        println!("Test is successfully created and written in to {}\n", args[4]);
        Command::new("notepad").arg(args[4].as_str()).spawn().expect("Failed to open file");
        exit(0);

    } else{
        clear_terminal();

        let mut user_answers: Vec<String> = vec![];

        for i in 0..parsed_data.len() {
            println!("{}. {} : ", i+1, parsed_data[i].0);
            let mut user_answer = String::new();
            match io::stdin().read_line(&mut user_answer){
                Ok(_) => {},
                Err(_) => {
                    println!("ERROR: Failed to read input\n");
                    exit(1);
                }
            }
            if user_answer.trim() == "%EXIT%" {
                println!("Okay, exiting...");
                exit(0);
            }
            user_answers.push(user_answer.trim().to_string());
            clear_terminal();
        }

        println!("Test overview: \n");
        let mut correct_count: i32 = 0;
        for i in 0..parsed_data.len() {
            if user_answers[i] == parsed_data[i].1 || user_answers[i] == "%CORRECT%" {
                correct_count += 1;
                println!("{}. {} - {}. Correct✔️\n", i+1, parsed_data[i].0, user_answers[i]);
            } else{
                println!("{}. {} - Correct answer is \"{}\", but you entered \"{}\". Incorrect❌\n", i+1, parsed_data[i].0, parsed_data[i].1,user_answers[i]);
            }

        }

        println!("\n-----------------------------------\n\n");

        println!("You got {}%({} / {})", (correct_count as f32 / parsed_data.len() as f32) * 100.0, correct_count, parsed_data.len());
    }





}



