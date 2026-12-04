use std::fs::File;

fn main() {
    let file_result = File::open("hello.txt");

    let file = match file_result {
        Ok(file) => file,

        Err(error) => panic!("Problem opening the file: {error:?}"),
    };
}
