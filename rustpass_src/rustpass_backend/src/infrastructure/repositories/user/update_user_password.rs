use tokio_postgres::Error;
use uuid::Uuid;

pub async fn update_user_password(
    user_id: Uuid,
    password_hash: &str,
    client: &tokio_postgres::Client,
) -> Result<(), Error> {
    client
        .execute(
            "UPDATE \"user\" SET password_hash = $1 WHERE id = $2",
            &[&password_hash, &user_id],
        )
        .await?;

    Ok(())
}
