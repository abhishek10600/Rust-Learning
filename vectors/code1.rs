// fn main() {
//     let mut v = Vec::new();
//
//     v.push(1);
//     v.push(2);
//     v.push(3);
//     v.push(4);
//
//     for i in v {
//         println!("{i}");
//     }
// }
//
//

// fn main() {
//     let mut v = vec![1100, 99, 56, 23];
//
//     let second: &i32 = &v[1];
//
//     println!("Second element is {second}");
//
//     let second: Option<&i32> = v.get(9);
//
//     match second {
//         Some(second) => println!("Second element is {second}"),
//
//         None => println!("There is no second element"),
//     }
// }
//

use std::io;

fn main() {
    let mut v = Vec::new();

    for i in 0..5 {
        let mut element = String::new();

        io::stdin()
            .read_line(&mut element)
            .expect("Failed to take input");

        let element: i32 = match element.trim().parse() {
            Ok(num) => num,

            Err(_) => {
                println!("Entered value is not an integer");

                return ();
            }
        };

        v.push(element);
    }

    // for i in &v {
    //     println!("{i}");
    // }

    for i in &mut v {
        let val = *i + 100;

        println!("{val}")
    }
}
