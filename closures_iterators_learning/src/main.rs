// #[derive(Debug, PartialEq, Copy, Clone)]
// enum ShirtColor {
//     Red,
//     Blue,
// }
//
// struct Inventory {
//     shirts: Vec<ShirtColor>,
// }
//
// impl Inventory {
//     fn give_away(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
//         user_preference.unwrap_or_else(|| self.most_stocked())
//     }
//
//     fn most_stocked(&self) -> ShirtColor {
//         let mut num_red = 0;
//         let mut num_blue = 0;
//
//         for color in &self.shirts {
//             match color {
//                 ShirtColor::Blue => num_blue += 1,
//                 ShirtColor::Red => num_red += 1,
//             }
//         }
//
//         if num_red > num_blue {
//             ShirtColor::Blue
//         } else {
//             ShirtColor::Red
//         }
//     }
// }
//
// fn main() {
//     let store = Inventory {
//         shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
//     };
//
//     let user_pref_1 = Some(ShirtColor::Red);
//     let giveaway = store.give_away(user_pref_1);
//
//     println!("User with preference {:?} gets {:?}", user_pref_1, giveaway);
//
//     let user_pref_2 = None;
//     let giveaway = store.give_away(user_pref_2);
//
//     println!("User with preference {:?} gets {:?}", user_pref_2, giveaway);
// }

// #[derive(Debug)]
// struct Rectangle {
//     width: u32,
//     breadth: u32,
// }
//
// fn main() {
//     let mut list = [
//         Rectangle {
//             width: 10,
//             breadth: 1,
//         },
//         Rectangle {
//             width: 3,
//             breadth: 5,
//         },
//         Rectangle {
//             width: 7,
//             breadth: 12,
//         },
//     ];
//
//     let mut num_of_operations = 0;
//
//     list.sort_by_key(|r| {
//         num_of_operations += 1;
//
//         r.width;
//     });
//
//     println!("{list:#?}, sorted in {num_of_operations} operations");
// }

fn main() {
    let v1 = vec![1, 2, 3, 4, 5];

    let v1_iter = v1.iter();

    for v in v1_iter {
        println!("{v}");
    }
}
