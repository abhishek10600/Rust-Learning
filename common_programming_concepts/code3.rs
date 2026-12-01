fn main() {
    let tup1: (i32, f64, u8) = (-24, 6.9, 2);

    let (x, y, z) = tup1;

    println!("Value of x: {x}");
    println!("Value of y: {y}");
    println!("Value of z: {z}");

    let v1 = tup1.0;
    let v2 = tup1.1;
    let v3 = tup1.2;

    // let v4 = tup1.3;

    println!("Value of v1: {v1}");
    println!("Value of v2: {v2}");
    println!("Value of v3: {v3}");
}
