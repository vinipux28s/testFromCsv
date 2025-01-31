
use scraper::{ElementRef, Selector};


pub(crate) struct Line{
    pub(crate) data: Vec<String>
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


impl Line {

    pub fn new(line_html: ElementRef) -> Line {
        let cell_selector = Selector::parse("td").unwrap();
        let cells: Vec<_> = line_html.select(&cell_selector).collect();

        let mut data: Vec<String> = Vec::new();
        for cell in cells{
            data.push(get_visible_text( cell ));
        }

        Line{ data }
    }

    pub fn at(&self, index: usize) -> String { self.data[index].clone() }

    pub fn field_equals(&self, index: usize, value: &str) -> bool { self.data[index] == value }

    pub fn field_contains(&self, index: usize, value: &str) -> bool { self.data[index].contains(value) }

    pub fn field_starts_with(&self, index: usize, value: &str) -> bool { self.data[index].starts_with(value) }

    pub fn field_ends_with(&self, index: usize, value: &str) -> bool { self.data[index].ends_with(value) }

}