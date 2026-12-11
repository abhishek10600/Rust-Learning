// use trpl::{Either, Html};
//
// async fn page_title(url: &str) -> (&str, Option<String>) {
//     let response_text = trpl::get(url).await.text().await;
//     let title = Html::parse(&response_text)
//         .select_first("title")
//         .map(|title| title.inner_html());
//
//     (url, title)
// }
//
// fn main() {
//     let args: Vec<String> = std::env::args().collect();
//
//     trpl::block_on(async {
//         let title_fut_1 = page_title(&args[1]);
//         let title_fut_2 = page_title(&args[2]);
//
//         let (url, maybe_title) = match trpl::select(title_fut_1, title_fut_2).await {
//             Either::Left(left) => left,
//             Either::Right(right) => right,
//         };
//
//         println!("{url} returned first");
//         match maybe_title {
//             Some(title) => println!("Its page title was: '{title}'"),
//             None => println!("It had no title."),
//         }
//     })
// }

use trpl::StreamExt;

fn main() {
    trpl::block_on(async {
        let arr = [1, 2, 3, 4, 5, 6, 7, 8, 9];

        let iter = arr.iter().map(|n| n * 2);

        let mut stream = trpl::stream_from_iter(iter);

        while let Some(value) = stream.next().await {
            println!("Value: {value}");
        }
    })
}
