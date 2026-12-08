use tokio::time::{sleep, Duration};

async fn fetch_food() -> i32 {
    println!("Fetching food index...");
    sleep(Duration::from_secs(2)).await;
    println!("Food index received!");
    120
}

async fn fetch_education() -> i32 {
    println!("Fetching education index...");
    sleep(Duration::from_secs(1)).await;
    println!("Education index received!");
    85
}

#[tokio::main]
async fn main() {
    println!("Starting program");

    // Schedule two separate tasks
    let food_task = tokio::spawn(fetch_food());
    let education_task = tokio::spawn(fetch_education());

    println!("Both tasks have been scheduled");

    // Wait for each task's result
    let food = food_task.await.unwrap();
    let education = education_task.await.unwrap();

    println!("Food index: {food}");
    println!("Education index: {education}");
}
