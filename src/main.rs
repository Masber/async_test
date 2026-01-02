use std::time::Duration;

async fn slow() {
    println!("Slow - start");
    let _ = tokio::time::sleep(Duration::from_secs(5)).await;
    println!("Slow - end");
}

async fn fast() {
    println!("Fast - start");
    println!("Fast - end");
}

fn test_copy_params(param_1: String, param_2: String) {
    println!("param 1: {} param 2: {}", param_1, param_2);
}

#[tokio::main]
async fn main() -> Result<(), String> {
    tokio::join!(slow(), fast());

    fast().await;

    let param_1 = String::from("1");
    let param_2 = String::from("2");

    test_copy_params(param_1, param_2);

    println!("param 1: {} param 2: {}", param_1, param_2);

    Ok(())
}

