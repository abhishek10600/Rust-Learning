use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let file_result = File::open("hello.txt");

    let file = match file_result {
        Ok(file) => file,

        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,

                Err(e) => panic!("Problem creating file: {e:?}"),
            },

            _ => {
                panic!("Problem opening the file: {error:?}")
            }
        },
    };
}
