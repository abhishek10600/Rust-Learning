use std::io;

struct Rectangle {
    length: usize,
    breadth: usize,
}

impl Rectangle {
    fn square(size: usize) -> Self {
        Self {
            length: size,
            breadth: size,
        }
    }

    fn get_length(&self) -> usize {
        self.length
    }

    fn get_breadth(&self) -> usize {
        self.breadth
    }

    fn area(&self) -> usize {
        self.length * self.breadth
    }
}

fn main() {
    let mut length = String::new();
    let mut breadth = String::new();
    let mut size = String::new();

    println!("Enter length: ");

    io::stdin()
        .read_line(&mut length)
        .expect("Unable to get input for length");

    let length: usize = match length.trim().parse() {
        Ok(num) => num,

        Err(_) => {
            println!("Length entered was not an integer");

            return ();
        }
    };

    println!("Enter breadth: ");

    io::stdin()
        .read_line(&mut breadth)
        .expect("Unable to get input for breadth");

    let breadth: usize = match breadth.trim().parse() {
        Ok(num) => num,

        Err(_) => {
            println!("Breadth entered was not an integer");

            return ();
        }
    };

    println!("Enter the size for the square: ");

    io::stdin()
        .read_line(&mut size)
        .expect("Unable to take input for size");

    let size: usize = match size.trim().parse() {
        Ok(num) => num,

        Err(_) => {
            println!("Size must be an integer");

            return ();
        }
    };

    let rec1 = Rectangle {
        length: length,
        breadth: breadth,
    };

    //     let area = calc_area(&rec1);
    //
    //     println!("Area of reactangle: {area}");
    //

    let area = rec1.area();

    let rec_length = rec1.get_length();

    let rec_breadth = rec1.get_breadth();

    println!("*** Metrics for Your Rectangle ***");

    println!("Length of reactangle: {rec_length}");

    println!("Breadth of reactangle: {rec_breadth}");

    println!("Area of reactangle: {area}");

    let square = Rectangle::square(size);

    let area = square.area();

    let square_lenth = square.get_length();

    let square_breadth = square.get_breadth();

    println!("*** Metrics for Your Square ***");

    println!("Length of square: {square_lenth}");

    println!("Breadth of square: {square_breadth}");

    println!("Area of square: {area}");
}

// fn calc_area(rectangle: &Rectangle) -> usize {
//     rectangle.length * rectangle.breadth
// }
