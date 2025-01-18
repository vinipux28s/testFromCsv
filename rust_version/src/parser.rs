use rand::Rng;
use scraper::{ElementRef, Html, Selector};

fn find<T: std::cmp::PartialEq>(array: &Vec<T>, item: &T) -> Option<usize> {
    let mut index:usize = 0;

    for i in array{
        if *i == *item {
            return Some(index);
        }
        index += 1;
    }

    None
}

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



fn get_visible_text(element: ElementRef) -> String {
    let mut result: String;
    let all_children_elements_text = element.text().collect::<Vec<_>>();

    if (all_children_elements_text.len() > 0){
        result = all_children_elements_text.join("");
    } else{
        result = "".parse().unwrap();
    }

    result
}

pub fn parse_html(data: &str, from_field:&str, to_field: &str, amount: &str) -> Result<Vec<(String, String)>, String> {
    let mut result: Vec<(String, String)> = Vec::new();

    let document = Html::parse_document(data);


    let mut from_field_index: i32 = -1;
    let mut to_field_index: i32 = -1;

    let field_selector = Selector::parse("thead > tr > th").unwrap();
    let fields: Vec<_> = document.select(&field_selector).collect();
    for i in 0..fields.len()-1 {
        let inner_html = fields[i].inner_html();
        let field;
        if let Some(res) = inner_html.rfind('>') {
            field = &inner_html[res+1 ..];
        } else{
            field = &inner_html;
        }

        if field == from_field {
            from_field_index = i as i32;
        } else if field == to_field {
            to_field_index = i as i32;
        }
    }
    if from_field_index == -1 {
        return Err(format!("ERROR: Couldn't find column with name '{}'\n", from_field));
    }
    if to_field_index == -1 {
        return Err(format!("ERROR: Couldn't find column with name '{}'\n", to_field));
    }



    let line_selector = Selector::parse("tbody > tr").unwrap();
    let mut lines: Vec<_> = document.select(&line_selector).collect();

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


    let cell_selector = Selector::parse("td").unwrap();

    let mut rng = rand::thread_rng();
    for i in 0..amount_of_words{
        let index:usize;
        if i == amount_of_words-1{
            index = 0;
        }else{
            index = rng.gen_range(1..=lines.len()-1);
        }

        let cells: Vec<_> = lines[index].select(&cell_selector).collect();
        //result.push((cells[from_field_index as usize].text().collect::<Vec<_>>()[0].to_string(), cells[to_field_index as usize].text().collect::<Vec<_>>()[0].to_string()));
        result.push((  get_visible_text(cells[from_field_index as usize]),   get_visible_text(cells[to_field_index as usize])  ) );
        lines.remove(index);

    }


    Ok(result)
}