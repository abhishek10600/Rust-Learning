fn main() {
    let s = String::from("This is a beautiful day");

    let word = get_first_word(&s);

    println!("First word: {word}");
}

fn get_first_word(s: &String) -> &str {
    let bytes = s.as_bytes(); // coverting string into array of bytes

    println!("bytes[0]: {}", bytes[0]);
    println!("bytes[1]: {}", bytes[1]);
    println!("bytes[2]: {}", bytes[2]);
    println!("bytes[3]: {}", bytes[3]);
    println!("bytes[4]: {}", bytes[4]);

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            println!("Empty space in bytes bytes[{i}]: {}", bytes[i]);

            return &s[0..i];
        }
    }

    &s[..]
}
