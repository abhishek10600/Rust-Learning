use std::thread;
use std::time::Duration;

// fn main() {
//     thread::spawn(|| {
//         for i in 1..10 {
//             println!("hi number {i} from spawned thread.");
//             thread::sleep(Duration::from_millis(1));
//         }
//     });
//
//     for i in 1..10 {
//         println!("hi number {i} from main thread.");
//         thread::sleep(Duration::from_millis(1));
//     }
// }

// fn main() {
//     let handle = thread::spawn(|| {
//         for i in 1..10 {
//             println!("Hi number {i} from spawned thread.");
//             thread::sleep(Duration::from_millis(3));
//         }
//     });
//
//     for i in 1..10 {
//         println!("Hi number {i} from main thread.");
//         thread::sleep(Duration::from_millis(1));
//     }
//
//     handle.join().unwrap();
// }

fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("Here is yout vector: {v:?}");
    });

    handle.join().unwrap();
}
