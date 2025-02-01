pub fn find<T: std::cmp::PartialEq>(array: &Vec<T>, item: &T) -> Option<usize> {
    let mut index:usize = 0;

    for i in array{
        if *i == *item {
            return Some(index);
        }
        index += 1;
    }

    None
}