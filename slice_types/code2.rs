fn main() {
    let arr: [i32; 6] = [1, 2, -9, 7, 6, 0];

    let slice = &arr[2..5];

    assert_eq!(slice, &[-9, 7, 6])
}
