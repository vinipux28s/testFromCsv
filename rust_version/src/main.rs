mod settings;

use std::cmp::max;
use std::fs::File;
use std::io::Write;
use std::string::ToString;
use rand::{random, Rng};
use rand::seq::SliceRandom;




/*-f - from column
-t - to column
-A - amount
-I - input file
-O output file
--set_default_input - set default input file
--set_default_output - set default output file*/

//static ENV_ARGS: &Vec<String> = &std::env::args().collect();
static CACHE_FILE_NAME: &str = "cache.txt";



fn parse_args() -> Option<Vec<String>>{

    let mut settings = settings::Settings::new();

    let env_args: Vec<String> = std::env::args().collect();


    let mut args: Vec<String> = vec![
        "WORD".to_string(),
        "TRANSLATION".to_string(),
        "10".to_string(),
        (&settings.default_input_file).to_string(),
        (&settings.default_output_file).to_string()
    ];

    for i in 0..env_args.len() {
        if env_args[i] == "--help" {
            println!("
            -f - from column
            -t - to column
            -A - amount
            -I - input file
            -O output file
            \n");
            return None
        }
        if env_args[i] == "-f" {
            args[0] = env_args[i+1].clone();
        }
        if env_args[i] == "-t" {
            args[1] = env_args[i+1].clone();
        }
        if env_args[i] == "-A" {
            args[2] = env_args[i+1].clone();
        }
        if env_args[i] == "-I" {
            args[3] = env_args[i+1].clone();
        }
        if env_args[i] == "-O" {
            args[4] = env_args[i+1].clone();
        }
        if env_args[i] == "--set_default_input" {
            settings.set_default_input(env_args[i+1].as_str());
            settings.save(CACHE_FILE_NAME);
            return None
        }
        if env_args[i] == "--set_default_output" {
            settings.set_default_output(env_args[i+1].as_str());
            settings.save(CACHE_FILE_NAME);
            return None
        }
        if env_args[i] == "--settings" {
            println!("{}", settings);
            return None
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


fn find<T: std::cmp::PartialEq>(array: &Vec<T>, item: &T) -> Option<usize> {
    let mut index:usize = 0;

    for i in array{
        if (*i == *item){
            return Some(index);
        }
        index += 1;
    }

    None
}

fn parse_data(data: &str, from_field:&str, to_field: &str, amount: &str) -> Result<Vec<(String, String)>, String> {
    let mut result: Vec<(String, String)> = Vec::new();

    // todo: check if works with &str
    let mut lines: Vec<&str> = data.split('\n').map(|x| x).collect();
    let mut fields: Vec<&str> = lines[0].split(",").map(|x| x).collect();
    let binding = fields[0].replace("\u{feff}", "");
    fields[0] = &*binding; // get rid of \ufeff


    //try to find index of 'from' field
    let from_field_index:usize;
    if let Some(result) = find(&fields, &from_field){
        from_field_index = result;
    }else{ return Err(format!("ERROR: Couldn't find column with name '{}'\n", from_field)); }

    //try to find index of 'to' field
    let to_field_index:usize;
    if let Some(result) = find(&fields, &to_field){
        to_field_index = result;
    }else{ return Err(format!("ERROR: Couldn't find column with name '{}'\n", from_field)); }


    let mut amount_of_words:i32;
    if amount == "*"{
        amount_of_words = lines.len() as i32;
    } else {
        amount_of_words = match amount.parse() {
            Ok(res) => {
                res
            }
            Err(_) => {
                return Err("ERROR: Amount must be numeric\n".to_string());
            }
        }
    }

    //send warning, if amount is bigger than amount of lines
    if amount_of_words > lines.len() as i32 {
        println!("WARNING: Amount specified {} is bigger than amount of lines in file({})\n", amount, lines.len().to_string().as_str());
        amount_of_words = lines.len() as i32;
    }


    let mut rng = rand::thread_rng();
    let mut max_line_index = lines.len() as i32 - 1;
    for _ in 0..max_line_index{
        let index = rng.gen_range(1..=max_line_index);
        let mut line = lines[index as usize].split(',');
        result.push((line.nth(from_field_index).unwrap().parse().unwrap(), line.nth(to_field_index).unwrap().parse().unwrap()));
        lines.remove(index as usize);

        max_line_index -= 1;
    }


    Ok(result)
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
    match std::fs::File::create(file_name) {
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


fn main() {
    let args: Vec<String>;
    if let Some(result) = parse_args() {
        args = result;
    } else { return; }


    let data:String;
    if let Some(result) = get_data_from_file(args[3].as_str()) {
        data = result;
    } else { return; }


    let parsed_data: Vec<(String, String)>;
    match parse_data(&data, &args[0], &args[1], &args[2]){
        Ok(result) => { parsed_data = result },
        Err(e) => {
            println!("{}", e); return;
        }
    }


    let output_string:String = create_test_text(&parsed_data);


    write_to_file(&args[4], &output_string);


    println!("Test is successfully created and written in to {}\n", args[4]);


}


