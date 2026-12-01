fn main() {
    let a: i32 = 35;
    let b: i32 = 28;

    let result = add(a, b);
    println!("Result was {}", result);

}


fn add(a: i32, b: i32) -> i32 {
    println!("Calling the add function");

    a + b
}