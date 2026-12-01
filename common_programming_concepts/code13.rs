fn main() {
    let arr: [i32; 5] = [100, 99, 98, 97, 96];

//     let mut index = 0;
//
//     while index < 5 {
//         println!("Value of array at index {index} is {}", arr[index]);
//
//         index += 1;
//     }
//
    for element in arr {
        println!("Value: {element}");
    }
}
