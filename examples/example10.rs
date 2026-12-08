use tokio::time::{sleep, Duration};

async fn source_a() -> &'static str {
    println!("Requesting data from Source A...");
    sleep(Duration::from_secs(3)).await;

    println!("Source A responded!");
    "Data from Source A"
}

async fn source_b() -> &'static str {
    println!("Requesting data from Source B...");
    sleep(Duration::from_secs(1)).await;

    println!("Source B responded!");
    "Data from Source B"
}

#[tokio::main]
async fn main() {
    println!("Starting requests...");

    tokio::select! {
        data = source_a() => {
            println!("Selected: {data}");
        }

        data = source_b() => {
            println!("Selected: {data}");
        }
    }

    println!("Program finished");
}
