use rand::Rng;
use scraper::{ElementRef, Html, Selector};
use crate::line::{Line};
use crate::condition::{simplify_expression};
use crate::FIELDS;
use crate::utils::find;


pub fn parse_csv(data: &str, from_field:&str, to_field: &str, amount: &str) -> Result<Vec<(String, String)>, String> {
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
    for _ in 0..amount_of_words{
        let index = rng.gen_range(1..=lines.len()-1);
        let mut line = lines[index as usize].split(',');
        result.push((line.nth(from_field_index).unwrap().parse().unwrap(), line.nth(to_field_index).unwrap().parse().unwrap()));
        lines.remove(index);

    }


    Ok(result)
}


pub fn get_fields(document: &Html, ) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    let field_selector = Selector::parse("thead > tr > th").unwrap();
    let fields: Vec<_> = document.select(&field_selector).collect();
    for i in 0..fields.len()-1 {
        let inner_html = fields[i].inner_html();
        if let Some(res) = inner_html.rfind('>') {
            result.push(inner_html[res + 1..].parse().unwrap());
        } else{
            result.push(inner_html.parse().unwrap());
        }
    }

    result
}



pub fn parse_html(data: &str, from_field:&str, to_field: &str, amount: &str, condition_tokens: &mut Vec<String>) -> Result<Vec<(String, String)>, String> {
    let mut result: Vec<(String, String)> = Vec::new();

    let document = Html::parse_document(data);

    let fields = get_fields(&document);
    *FIELDS.lock().unwrap() = fields;
    let from_field_index: i32;
    let to_field_index: i32;

    if let Some(result) = find(&FIELDS.lock().unwrap(), &(from_field.parse().unwrap())){
        from_field_index = result as i32;
    }else{ return Err(format!("ERROR: Couldn't find column with name '{}'\n", from_field)); }

    if let Some(result) = find(&FIELDS.lock().unwrap(), &(to_field.parse().unwrap())){
        to_field_index = result as i32;
    }else{ return Err(format!("ERROR: Couldn't find column with name '{}'\n", to_field)); }



    let line_selector = Selector::parse("tbody > tr").unwrap();
    let mut lines: Vec<_> = document.select(&line_selector).map(|el| Line::new(el)).collect();

    for i in (0..lines.len()).rev() {
        let satisfies_requirement: bool;
        match simplify_expression(&mut condition_tokens.clone(), &lines[i]){
            Ok(res) => satisfies_requirement = res,
            Err(e) => {
                println!("{}", e);
                std::process::exit(1);
            }
        }
        if !satisfies_requirement{
            lines.remove(i);
        }
    }


    let mut amount_of_words_needed:i32;
    if amount == "*" {
        amount_of_words_needed = lines.len() as i32;
    }else {
        amount_of_words_needed = match amount.parse() {
            Ok(res) => {
                res
            }
            Err(_) => {
                return Err("ERROR: Amount must be numeric\n".to_string());
            }
        }
    }

    //send warning, if amount is bigger than amount of lines
    if amount_of_words_needed > lines.len() as i32 {
        println!("WARNING: Amount specified {} is bigger than amount of lines, satisfying conditions({})\n", amount, lines.len());
        amount_of_words_needed = lines.len() as i32;
    }




    let mut rng = rand::thread_rng();
    for i in 0..amount_of_words_needed{
        let index:usize;
        if i == amount_of_words_needed-1{
            index = 0;
        }else{
            index = rng.gen_range(1..=lines.len()-1);
        }


        result.push((lines[index].at(from_field_index as usize), lines[index].at(to_field_index as usize)  ) );
        lines.remove(index);

    }


    Ok(result)
}