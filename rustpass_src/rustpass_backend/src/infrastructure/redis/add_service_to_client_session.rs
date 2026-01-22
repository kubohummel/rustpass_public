use redis::{AsyncTypedCommands, RedisError};
use uuid::Uuid;

use crate::infrastructure::models::redis::client_session::ClientSession;
use crate::infrastructure::redis::constants::SESSION_PREFIX;

pub async fn add_service_to_client_session(
    session_id: Uuid,
    service_id: Uuid,
    redis_client: &redis::Client,
) -> Result<(), RedisError> {
    let mut conn = redis_client.get_multiplexed_async_connection().await?;

    let key = format!("{SESSION_PREFIX}{session_id}");

    let session_json: String = match conn.get(&key).await? {
        Some(json) => json,
        None => {
            return Err(RedisError::from((
                redis::ErrorKind::NoValidReplicasFoundBySentinel, //TOTO TREBA SPRAVNEJIE
                "Client session not found",
            )));
        }
    };
    let mut client_session: ClientSession = serde_json::from_str(&session_json)?;

    if !client_session.current_services.contains(&service_id) {
        client_session.current_services.push(service_id);
    }

    let updated_session_json = serde_json::to_string(&client_session)?;
    conn.set_ex(&key, updated_session_json, client_session.expires_at)
        .await?;

    Ok(())
}
