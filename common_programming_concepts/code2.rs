fn main() {
    let x = 6;

    let x = x + 1; // 7

    {
        let x = x * 7; // 49

        println!("Value of x inside scope: {x}"); // 49
    }

    println!("Value of x outside scope: {x}"); // 7
}
