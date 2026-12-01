fn main() {
    
    let list = vec![1, 2, 3, 4, 5];   

    let new_list: Vec<i32> = list.iter()
        .map(|i| i * 3)
        .map(|i| i + 1)
        .map(|i| i / 2)
        .collect();
    
    println!("{:?}", new_list);
}
