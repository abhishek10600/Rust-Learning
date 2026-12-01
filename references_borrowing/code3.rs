fn main() {
    let mut s = String::from("Abhishek");

    let r1 = &s;
    let r2 = &s;
    // let r3 = &mut s;

    println!("r1 = {r1} and r2 = {r2}");

    let r3 = &mut s;

    println!("r3 = {r3}");
}
