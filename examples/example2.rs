
use tokio::time::{sleep, Duration};

async fn make_tea() {
    println!("Making tea...");
    sleep(Duration::from_secs(2)).await;
    println!("Tea is ready!");
}

#[tokio::main]
async fn main() {
    println!("Start");

    make_tea().await;

    println!("End");
}
