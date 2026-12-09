// fn main() {
//
//     let b = Box::new(5);
//
//     println!("Value of b: {b}");
//
// }

fn main() {
    let x = 5;
    let y = &x;

    assert_eq!(5, x);
    assert_eq!(5, *y);
}
