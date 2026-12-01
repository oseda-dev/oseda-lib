use std::{thread, time::Duration};


async fn get_size() -> usize {
    10
}

async fn fetch_count() -> usize {

    42 + get_size().await
}

fn main() {
    // since this is a compiler generated type
    // have to let type inference take the wheel
    let fut = fetch_count();
}

fn main() {
    // started automatically
    let handle = thread::spawn(|| {
        
        for i in 1..5 {
            println!("Worker thread: {}", i);

            thread::sleep(Duration::from_millis(500));
        }

        // task can eventually return a value
        42
    });

    let value = handle.join().unwrap();

    println!("value was: {value}")


}
