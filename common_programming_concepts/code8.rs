fn main() {
    let val = plus_two(6);

    println!("Value: {val}");
}

fn plus_two(x: i32) -> i32 {
    // x + 2 -> this is also a return

    return x + 2;
}
