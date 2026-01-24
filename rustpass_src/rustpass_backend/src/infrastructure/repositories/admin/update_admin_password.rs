use tokio_postgres::Error;
use uuid::Uuid;

pub async fn update_admin_password(
    admin_id: Uuid,
    password_hash: &str,
    client: &tokio_postgres::Client,
) -> Result<(), Error> {
    client
        .execute(
            "UPDATE \"admin\" SET password_hash = $1 WHERE id = $2",
            &[&password_hash, &admin_id],
        )
        .await?;

    Ok(())
}
