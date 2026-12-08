use tokio::time::{sleep, Duration};

async fn fetch_food_index() -> i32 {
    println!("Fetching food index...");

    sleep(Duration::from_secs(3)).await;

    println!("Food index received!");
    120
}

async fn fetch_education_index() -> i32 {
    println!("Fetching education index...");

    sleep(Duration::from_secs(1)).await;

    println!("Education index received!");
    85
}

#[tokio::main]
async fn main() {
    println!("Starting data fetch...");

    let (food, education) = tokio::join!(
        fetch_food_index(),
        fetch_education_index()
    );

    println!("Both indices received!");
    println!("Food index: {food}");
    println!("Education index: {education}");
}
