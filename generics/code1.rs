struct S1<T> {
    x: T,
    y: T,
}

struct S2<T, U> {
    x: T,
    y: U,
}

fn main() {
    let integer = S1 { x: 1, y: 2 };
    let float = S1 { x: 1.5, y: 2.8 };

    let s2 = S2 { x: 1, y: 7.8 };
    let s2 = S2 { x: 5.7, y: 2 };
}
