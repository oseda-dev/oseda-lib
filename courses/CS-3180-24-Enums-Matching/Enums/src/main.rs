
#[derive(Debug)]
enum State {
    Alabama,
    Alaska,
    // ...
    Ohio,
    Wyoming
}

// all sub enums must also derive debug
#[derive(Debug, PartialEq)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter
}


fn main() {
    let c1 = Coin::Dime;

    if c1 == Coin::Dime {
        println!("You have 10 cents!");
    }
}
