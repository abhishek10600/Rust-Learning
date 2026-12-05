// fn main() {
//     let r;
//
//     {
//         let x = 5;
//
//         r = &x;
//     }
//
//     println!("r: {r}");
// }

// fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
//     if x.len() > y.len() { x } else { y }
// }
//
// fn main() {
//     let str1 = String::from("abhishek");
//
//     let str2 = "sharma";
//
//     let result = longest(str1.as_str(), str2);
//
//     println!("result: {result}");
// }

// fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
//     if s1.len() > s2.len() { s1 } else { s2 }
// }
//
// fn main() {
//     let s1 = String::from("abhishek");
//
//     {
//         let s2 = "sharma";
//         let result = longest(s1.as_str(), s2);
//
//         println!("Result: {result}");
//     }
// }

struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn main() {
    let novel = String::from("Hello. I am Abhishek Sharma. I am a software engineer");

    let first_sentence = novel.split(".").next().unwrap();

    let i = ImportantExcerpt {
        part: first_sentence,
    };
}
