fn main() {
    let s1 = give_ownership();

    let s2 = takes_and_gives_back(s1);

    println!("{s1}");

    // println!("{s2}");
}

fn give_ownership() -> String {
    let s1 = String::from("Abhishek");

    s1
}

fn takes_and_gives_back(s: String) -> String {
    s
}
