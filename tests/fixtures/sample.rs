fn main() {
    println!("Hello, world!");
}

mod utils;

pub struct Config {
    pub path: String,
}

impl Config {
    fn new() -> Self {
        Config { path: String::new() }
    }
}

pub trait Executor {
    fn execute(&self);
}
