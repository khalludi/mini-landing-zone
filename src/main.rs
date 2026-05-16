use aws_sdk_sts as sts;
use aws_config::BehaviorVersion;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let config = aws_config::defaults(BehaviorVersion::latest())
        .profile_name("sap-learning")
        .load()
        .await;
    let client = sts::Client::new(&config);
    let result = client.get_caller_identity()
        .send()
        .await?;

    println!("Account: {}", result.account().unwrap_or_default());
    println!("ARN: {}", result.arn().unwrap_or_default());

    Ok(())
}
