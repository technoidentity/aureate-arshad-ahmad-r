use tokio::time::{sleep, Duration};

async fn fetch_index() -> i32 {
    println!("Fetching index...");

    sleep(Duration::from_secs(2)).await;

    println!("Index received!");
    120
}

#[tokio::main]
async fn main() {
    tokio::select! {
        value = fetch_index() => {
            println!("Index value: {value}");
        }

        _ = sleep(Duration::from_secs(1)) => {
            println!("Timed out! The index took too long.");
        }
    }

    println!("Program finished");
}
