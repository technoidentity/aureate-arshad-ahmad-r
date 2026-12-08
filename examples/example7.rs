use tokio::time::{sleep, Duration};

async fn fetch_index() -> i32 {
    println!("1. Fetching index...");

    sleep(Duration::from_secs(2)).await;

    println!("3. Index received!");
    120
}

#[tokio::main]
async fn main() {
    println!("Starting program");

    let task = tokio::spawn(fetch_index());

    println!("2. Main can do other work");

    let value = task.await.unwrap();

    println!("4. Index value: {value}");
}
