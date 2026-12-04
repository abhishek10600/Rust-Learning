fn largest_value<T>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for element in list {
        if element > largest {
            largest = element;
        }
    }

    largest
}

fn main() {
    let v = vec![7823, 23, 19191, 45, 1];

    let result = largest_value(&v);

    println!("Largest: {result}");

    let v = vec!['a', 'b', 'h', 'i', 's', 'h', 'e', 'k'];

    let result = largest_value(&v);

    println!("Largest: {result}");
}
