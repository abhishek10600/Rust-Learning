fn main() {
    // print_num(-4);

    // print_unit_value(56, 'h');

    print_score(8, "runs");
}

fn print_num(num: i32) {
    println!("Num: {num}");
}

fn print_unit_value(num1: i32, unit: char) {
    println!("Value: {num1} and unit: {unit}");
}

fn print_score(val: i32, unit: &str) {
    println!("You score is {val} {unit}");
}
