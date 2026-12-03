#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    Texas,
    Seattle,
    New_York,
    California,
    Florida,
}

impl UsState {
    fn existed_in(&self, year: u32) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
            UsState::Texas => year >= 1970,
            UsState::Seattle => year >= 1980,
            UsState::New_York => year >= 1790,
            UsState::California => year >= 1990,
            UsState::Florida => year >= 2000,
        }
    }
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State: {state:?}!");

            return 25;
        }
    }
}

fn describe_state_quarter(coin: Coin) -> Option<String> {
    let state = if let Coin::Quarter(state) = coin {
        state
    } else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old for America!"))
    } else {
        Some(format!("{state:?} is pretty new for America!"))
    }
}

fn main() {
    value_in_cents(Coin::Quarter(UsState::California));

    describe_state_quarter(Coin::Quarter(UsState::New_York));
}
