use tokio::time::{sleep, Duration};

async fn fetch_index() {
    println!("Fetching index data...");

    sleep(Duration::from_secs(2)).await;

    println!("Index data received!");
}

#[tokio::main]
async fn main() {
    println!("Program started");

    fetch_index().await;

    println!("Program finished");
}
