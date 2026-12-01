fn main() {
    let mut count = 0;

    'counting_up: loop {
        println!("Count: {count}");

        let mut remaining = 10;

        loop {
            println!("Remaining: {remaining}");

            if remaining == 9 {
                break;
            }

            if count == 2 {
                break 'counting_up;
            }

            remaining = remaining - 1;
        }

        count = count + 1;
    }

    println!("Final count: {count}");
}
