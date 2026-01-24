use redis::AsyncCommands;

pub async fn delete_password_reset_token(
    redis_client: &redis::Client,
    email: &str,
) -> Result<(), redis::RedisError> {
    let mut conn = redis_client
        .get_multiplexed_async_connection()
        .await?;

    let key = format!("password_reset:{}", email);
    
    let _: () = conn.del(&key)
        .await?;

    Ok(())
}
