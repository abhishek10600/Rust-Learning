fn main() {
    let s = String::from("Abhishek");

    take_ownership(s);

    let x = 56;

    make_copy(x);

    // println!("{s}");

    println!("{x}");
}

fn take_ownership(s1: String) {
    println!("{s1}");
}

fn make_copy(x1: i32) {
    println!("{x1}");
}
