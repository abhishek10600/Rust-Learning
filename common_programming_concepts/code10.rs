fn main() {
    let mut counter = 0;

    let result = loop {
        counter = counter + 1;

        if (counter == 10) {
            break counter * 10;
        }
    };

    println!("Value of result: {result}");
}
