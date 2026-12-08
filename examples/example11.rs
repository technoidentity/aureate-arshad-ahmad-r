use std::time::Duration;
use tokio::time::sleep;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let slow = tokio::spawn(async {
        println!("Slow task started");

        // Blocks the only runtime thread
        std::thread::sleep(Duration::from_secs(3));

        println!("Slow task finished");
    });

    let fast = tokio::spawn(async {
        println!("Fast task started");

        sleep(Duration::from_secs(1)).await;

        println!("Fast task finished");
    });

    slow.await.unwrap();
    fast.await.unwrap();
}
