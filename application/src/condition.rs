use crate::FIELDS;
use crate::line::Line;
use crate::utils::find;



enum Operator {
    Equals,
    Contains,
    StartsWith,
    EndsWith,
}

fn operator_from_string(operator: &str) -> Result<Operator, String> {
    match operator {
        "=" => { Ok(Operator::Equals) }
        "*=" => { Ok(Operator::Contains) }
        "|=" => { Ok(Operator::StartsWith) }
        "$=" => { Ok(Operator::EndsWith) }
        /*"||" => { Ok(Operator::OR) }
        "&&" => { Ok(Operator::AND) }
        "(" => { Ok(Operator::OpenBrackets) }
        ")" => { Ok(Operator::CloseBrackets) }*/
        _ => { Err(format!("Invalid operator \"{}\"", operator)) }
    }
}




pub fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current_token = String::new();

    let chars: Vec<char> = input.chars().collect();


    let mut i: usize = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '"' => {
                if !current_token.is_empty() {
                    tokens.push(current_token.clone());
                    current_token.clear();
                }

                'complex_value_loop: while i < chars.len() {
                    i += 1;
                    match chars[i] {
                        '"' => {
                            tokens.push(current_token.clone());
                            current_token.clear();
                            break 'complex_value_loop;
                        }
                        _ => {
                            current_token.push(chars[i]);
                        }
                    }
                }
            }
            ' ' | '\t' | '\n' => {
                if !current_token.is_empty() {
                    tokens.push(current_token.clone());
                    current_token.clear();
                }
            },
            '*' | '|' | '$' => {
                if let Some(next_char) = chars.get(i + 1) {
                    if *next_char == '=' {
                        i += 1;
                        if !current_token.is_empty() {
                            tokens.push(current_token.clone());
                            current_token.clear();
                        }

                        tokens.push(format!("{}=", c));
                    } else {
                        current_token.push(c);
                    }
                } else {
                    current_token.push(c);
                }
            },
            '=' => {
                if !current_token.is_empty() {
                    tokens.push(current_token.clone());
                    current_token.clear();
                }
                tokens.push("=".to_string());
            },
            '(' | ')' => {
                if !current_token.is_empty() {
                    tokens.push(current_token.clone());
                    current_token.clear();
                }
                tokens.push(c.to_string());
            }
            _ => {
                current_token.push(c);
            }
        }
        i += 1;
    }
    if !current_token.is_empty() {
        tokens.push(current_token);
    }

    tokens
}

fn evaluate_simple_equation(left_part: &str, operator: Operator, right_part: &str, line: &Line) -> Result<Vec<String>, String> {
    let answer:bool;
    match operator {
        /*Operator::OpenBrackets | Operator::CloseBrackets => {
            println!("Got unexpected operator while evaluating simple equation");
            answer = false;
        }*/
        Operator::Equals => {
            answer = line.at(find(&FIELDS.lock().unwrap(), &left_part.to_string()).unwrap_or(0)) == right_part;
        }
        Operator::Contains => {
            answer = line.at(find(&FIELDS.lock().unwrap(), &left_part.to_string()).unwrap_or(0)).contains(right_part)
        }
        Operator::StartsWith => {
            answer = line.at(find(&FIELDS.lock().unwrap(), &left_part.to_string()).unwrap_or(0)).starts_with(right_part);
        }
        Operator::EndsWith => {
            answer = line.at(find(&FIELDS.lock().unwrap(), &left_part.to_string()).unwrap_or(0)).ends_with(right_part);
        }

    }

    if answer{
        Ok(vec!["%TRUE%".to_string()])
    } else{
        Ok(vec!["%FALSE%".to_string()])
    }

}

pub fn simplify_expression(tokens: &mut Vec<String>, line: &Line) -> Result<bool, String> {
    while let Some(opening_brackets_index) = find(tokens, &"(".to_string()) {
        let mut opening_bracket_amount = 1;
        let mut closing_bracket_amount = 0;

        let mut closing_brackets_index_option: Option<usize> = None;
        for i in opening_brackets_index+1..tokens.len() {
            if tokens[i] == "(" {
                opening_bracket_amount += 1;
            } else if tokens[i] == ")" {
                closing_bracket_amount += 1;
            }
            if opening_bracket_amount == closing_bracket_amount {
                closing_brackets_index_option = Some(i);
                break;
            }
        }

        if closing_brackets_index_option.is_none() {
            return Err("ERROR: Incorrect argument(Unbalanced brackets)".to_string());
        }
        let closing_brackets_index = closing_brackets_index_option.unwrap();

        match simplify_expression(&mut tokens[opening_brackets_index + 1..closing_brackets_index].to_vec(), line){
            Ok(simplified_value) => {
                tokens.splice(opening_brackets_index..closing_brackets_index+1, if simplified_value{
                    vec!["%TRUE%".to_string()]
                } else{
                    vec!["%FALSE%".to_string()]
                });
            },
            Err(err) => return Err(err),
        }

    }

    for i in (0..tokens.len()).rev() {
        match tokens[i].as_str() {
            "=" | "*=" | "|=" | "$=" => {
                tokens.splice(i-1..i+2, evaluate_simple_equation(&tokens[i - 1], operator_from_string(&tokens[i]).unwrap(), &tokens[i + 1], &line)?);
            }
            _ => {}
        }
    }

    while let Some(not_operator_index) = find(tokens, &"!".to_string()) {
        tokens.splice(not_operator_index..not_operator_index+2, if tokens[not_operator_index+1] == "%FALSE%"{
            vec!["%TRUE%".to_string()]
        } else {
            vec!["%FALSE%".to_string()]
        });
    }


    while let Some(or_operator_index) = find(tokens, &"||".to_string()) {
        tokens.splice(or_operator_index-1..or_operator_index+2, if tokens[or_operator_index-1] == "%TRUE%" || tokens[or_operator_index+1] == "%TRUE%" {
            vec!["%TRUE%".to_string()]
        } else {
            vec!["%FALSE%".to_string()]
        });
    }

    while let Some(and_operator_index) = find(tokens, &"&&".to_string()) {
        tokens.splice(and_operator_index-1..and_operator_index+2,if tokens[and_operator_index-1] == "%TRUE%" && tokens[and_operator_index+1] == "%TRUE%" {
            vec!["%TRUE%".to_string()]
        } else {
            vec!["%FALSE%".to_string()]
        });
    }


    Ok(tokens.len() == 0 || tokens[0] == "%TRUE%")
}

