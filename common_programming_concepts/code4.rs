use std::io;

fn main() {
    let nums: [i32; 5] = [-4, 7, 1, 9, 2];

    let mut index = String::new();

    println!("Enter the index(0-4)");

    io::stdin()
        .read_line(&mut index)
        .expect("Unable to get user input");

    let index: usize = match index.trim().parse() {
        Ok(num) => num,

        Err(_) => {
            println!("Invalid input. Please enter a number");

            return;
        }
    };

    let value = nums[index];

    println!("Value: {value}");
}
