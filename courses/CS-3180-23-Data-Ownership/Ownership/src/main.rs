// attempts to create a side-effect 
fn change(some_string: &mut String){
    some_string.push_str(", world!");
}


fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let a = 5;
    let b = 6;
    
    let sum = add(a, b);
    println!("{a} + {b} = {sum}")
}
