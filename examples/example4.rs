async fn say_hello() {
    println!("Hello!");
}

#[tokio::main]
async fn main() {
    println!("Start");

    let future = say_hello();

    println!("End");
}
