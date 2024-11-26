use std::fs::File;
use std::io::Write;
use rand::seq::SliceRandom;



/*-f - from column
-t - to column
-A - amount
-I - input file
-O output file*/

//static ENV_ARGS: &Vec<String> = &std::env::args().collect();


fn parse_args() -> Option<Vec<String>>{

    let env_args: Vec<String> = std::env::args().collect();

    let mut args: Vec<String> = vec![
        "WORD".to_string(),
        "TRANSLATION".to_string(),
        "10".to_string(),
        "data.csv".to_string(),
        "test.txt".to_string()
    ];

    for i in 0..env_args.len() {
        if env_args[i] == "--help" {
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
    }

    Some(args)
}

fn main() {
    let args = parse_args();

    if args.is_none() {
        println!("
            -f - from column
            -t - to column
            -A - amount
            -I - input file
            -O output file
            \n");
    } else{
        let args = args.unwrap();
        let mut output_string:String = "---------TEST FROM CSV-------\n\n\n\n\n".to_string();  //string, which conatins value which should be written to output file
        let mut test_string: String = "".to_string(); // string with test( 1. value - )
        let mut answers_string: String = "".to_string(); //strings, which contains value which should be written to answers part

        //get data from file provided
        let mut data:String;
        match std::fs::read_to_string(args[3].clone()) {
            Ok(result) => { //check if successful
                data = result;
            }
            Err(_) => {
                println!("ERROR: No file '{}' found.", args[3].as_str()); // message when input file was not found
                return;
            }
        }

        let mut lines: Vec<String> = data.split('\n').map(|x| x.to_string()).collect();
        let mut fields: Vec<String> = lines[0].split(",").map(|x| x.to_string()).collect();
        fields[0] = fields[0].replace("\u{feff}", ""); // get rid of \ufeff

        //try to find index of 'from' field
        let mut from_field_index:usize=0;
        let mut found: bool = false;
        for i in 0..fields.len() {
            if fields[i] == args[0] {
                from_field_index = i;
                found = true;
                break;
            }
        }
        if !found { println!("ERROR: Couldn't find column with name '{}'\n", args[0].as_str()); return; }

        //try to find index of 'to' field
        let mut to_field_index:usize=0;
        let mut found: bool = false;
        for i in 0..fields.len(){
            if fields[i] == args[1] {
                to_field_index = i;
                found = true;
                break;
            }
        }
        if !found { println!("ERROR: Couldn't find column with name '{}'\n", args[1].as_str()); return; }

        //shuffle lines
        lines.remove(0);
        lines.shuffle(&mut rand::thread_rng());

        //get amount
        let mut amount:i32 = 0;
        if args[2].as_str() == "*"{
            amount = lines.len() as i32;
        } else {
            let amount_result = args[2].parse();
            match amount_result {
                Ok(res) => {
                    amount = res;
                }
                Err(_) => {
                    println!("ERROR: Amount must be numeric\n");
                    return;
                }
            }
        }


        //send warning, if amount is bigger than amount of lines
        if amount > lines.len() as i32 {
            println!("WARNING: Amount specified {} is bigger than amount of lines in file({})\n", args[2].as_str(), lines.len().to_string().as_str());
            amount = lines.len() as i32;
        }

        //fill in test_string and answer_string
        for i in 0..amount as usize {
            test_string += &((i+1).to_string() + ". " + lines[i].split(",").map(|x| x).collect::<Vec<_>>()[from_field_index] + " - \n");
            answers_string += &((i+1).to_string() + ". " + lines[i].split(",").map(|x| x).collect::<Vec<_>>()[from_field_index] + " - " + lines[i].split(",").map(|x| x).collect::<Vec<_>>()[to_field_index] + "\n");
        }

        //append test and answers
        output_string += &test_string;
        for _i in 0..20 { output_string += "\n"; }
        output_string += &answers_string;
        for _i in 0..5 { output_string += "\n"; }

        //add a footer
        output_string += "---------TEST FROM CSV-------\n";
        output_string += "created by viniwell28 on github\n";

        //write to output file
        let mut output_file:File;
        match std::fs::File::create(args[4].clone()) {
            Ok(result) => {
                output_file = result;
            }
            Err(_) => {
                println!("ERROR: Failed to open {}\n", args[4].as_str());
                return;
            }
        }

        match output_file.write_all(output_string.as_bytes()) {
            Ok(_) => {
                println!("Test is successfully created and written in to {}\n", args[4].as_str());
            },
            Err(_) => {
                println!("ERROR: Failed to write to {}\n", args[4].as_str());
            }
        }



    }

}


