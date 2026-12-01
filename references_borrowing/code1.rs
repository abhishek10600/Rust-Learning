fn main() {
    let s1 = String::from("Abhishek");

    let length = calculate_length(&s1);

    println!("Length: {length}");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
