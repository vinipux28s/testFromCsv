use std::fmt::Formatter;
use std::fs::File;
use std::io::Write;
use crate::{CACHE_FILE_NAME};

#[derive (Clone)]
pub(crate) struct Settings{
    pub(crate) default_input_file: String,
    pub(crate) default_output_file: String
}


impl Settings {

    pub(crate) fn new() -> Settings {

        let data: Vec<String> = match std::fs::read_to_string(CACHE_FILE_NAME) {
            Ok(res) => { res.split("\n").map(|x| x.to_string()).collect() }
            Err(_) => { vec!["data.html".to_string(), "test.txt".to_string()] }
        };


        Settings {
            default_input_file: data[0].to_string(),
            default_output_file: data[1].to_string()
        }
    }

    pub(crate) fn set_default_input(&mut self, path: &str) {
        self.default_input_file = path.to_string();
    }
    pub(crate) fn set_default_output(&mut self, path: &str) {
        self.default_output_file = path.to_string();
    }



    pub fn to_string(&self) -> String {
        format!("{}\n{}", self.default_input_file, self.default_output_file)
    }

    pub fn save(&self, path: &str) -> () {
        let mut file: File = match std::fs::File::create(path) {
            Ok(result) => {
                result
            }
            Err(_) => {
                println!("ERROR: Failed to create {}\n", path);
                return;
            }
        };

        match file.write_all(self.to_string().as_bytes()) {
            Ok(_) => {
                println!("Successfully saved settings\n");
            }
            Err(_) => {
                println!("ERROR: Failed to write to {}\n", path);
            }
        }
    }

}



impl std::fmt::Display for Settings {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "\nDefault input file: {}\nDefault output file: {}\n", self.default_input_file, self.default_output_file)
    }
}