
fn first_or_default<T> (vec: Vec<T>, def: T) -> T {

    let maybe_first = vec.into_iter().next();

    match maybe_first {
        Some(first) => first,
        None => def,
    }

}

// oversimplification again, requiring a lifetime specifier
fn first_or_default_str(vec: Vec<&str>, def: &str) -> &str {
    let maybe_first = vec.into_iter().next();

    match maybe_first {
        Some(first) => first,
        None => def,
    }
}

fn first_or_default_i32(vec: Vec<i32>, def: i32) -> i32 {
    let maybe_first = vec.into_iter().next();

    match maybe_first {
        Some(first) => first,
        None => def,
    }
}


fn main() {
    let vec1: Vec<&str> = vec![
        "Alice",
        "Bob",
        "Charlie",
    ];

    let vec2: Vec<i32> = vec![
        1, 2, 3
    ];

    let value1 = first_or_default(vec1, "Derek");
    let value2 = first_or_default(vec2, 0);
}
