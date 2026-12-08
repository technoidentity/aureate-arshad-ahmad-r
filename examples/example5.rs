use tokio::time::{sleep, Duration};

async fn make_tea() {
    println!("Making tea...");
    sleep(Duration::from_secs(2)).await;
    println!("Tea is ready!");
}

async fn make_coffee() {
    println!("Making coffee...");
    sleep(Duration::from_secs(1)).await;
    println!("Coffee is ready!");
}

#[tokio::main]
async fn main() {
    tokio::join!(
        make_tea(),
        make_coffee()
    );

    println!("Both are ready!");
}
