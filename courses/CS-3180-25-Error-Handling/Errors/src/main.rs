fn divide(num: f64, denom: f64) -> Result<f64, String> {
    if denom == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(num / denom)
    }
}

// use the () type for nothing
fn run_division() -> Result<(), String> {
    // send an error to the caller, or unpack the value
    let result = divide(10.0, 2.0)?; 

    println!("Division was: {result}");
    
    Ok(())
}

// you can actually have main return a Result
fn main() -> Result<(), String> {

    let x = 10.0;
    let y = 0.0;

    let res = run_division()?;

    Ok(())
}
