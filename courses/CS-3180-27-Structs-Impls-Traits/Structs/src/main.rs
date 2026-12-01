struct User {
    active: bool,
    email: String,
    sign_in_count: u64,
}

struct SimpleColor {
    red: bool,
    green: bool,
    blue: bool,
}

enum Role {
    Regular,
    Moderator,
    Administrator,
}

fn update_profile(user: &mut User) {
    let name_ref = &user.email; // immutable borrow
    user.sign_in_count += 1;    // mutable access
    println!("User: {}", name_ref);
}


struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {

    fn new(wid: u32, hgt: u32) -> Self {
        Rectangle { width: wid, height: hgt }
    }

    // you will usually want to borrow self here
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let rect = Rectangle::new(50, 70);

    let area = rect.area();


    let article = NewsArticle {
        headline: "New Class!".into(),
        location: "355".into(),
        author: "Reese".into(),
        content: "CS-3180".into(),
    };

    let post = SocialPost {
        username: "BobIsCool".into(),
        content: "Subscribe to bob".into(),
        reply: false,
        repost: false,
    };

    log_data(&article);
    log_data(&post);
}

pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        // string format macro
        format!("{}, by {} ({})", 
            self.headline, 
            self.author, 
            self.location)
    }
}


struct SocialPost {
    username: String,
    content: String,
    reply: bool,
    repost: bool,
}

impl Summary for SocialPost {
    fn summarize(&self) -> String {
        format!("{}: {}", 
            self.username, 
            self.content)
    }
}

fn log_data(record: &impl Summary){
    println!("Logged: {}", record.summarize());
}