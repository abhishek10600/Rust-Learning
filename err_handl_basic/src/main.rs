use std::io;

fn main() {
    let mut v = Vec::new();

    let mut size = String::new();

    println!("Enter the size of array: ");

    io::stdin()
        .read_line(&mut size)
        .expect("Unable to take input");

    let size: i32 = match size.trim().parse() {
        Ok(num) => num,

        Err(_) => {
            println!("Entered value is not an integer");

            return ();
        }
    };

    for i in 0..size {
        let mut element = String::new();

        io::stdin()
            .read_line(&mut element)
            .expect("Unable to take input");

        let element: i32 = match element.trim().parse() {
            Ok(num) => num,

            Err(_) => {
                println!("Entered value is not an integer");

                return ();
            }
        };

        v.push(element);
    }

    let mut index = String::new();

    println!("Please enter the index of the element you want to search: ");

    io::stdin()
        .read_line(&mut index)
        .expect("Unable to take input");

    let index: usize = match index.trim().parse() {
        Ok(num) => num,

        Err(_) => {
            println!("Entered value is not an integer");

            return ();
        }
    };

    let found_element = v[index];

    println!("Element found: {found_element}");
}
