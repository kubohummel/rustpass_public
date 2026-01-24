use tokio_postgres::Error;

pub async fn get_user_by_email(
    email: &str,
    client: &tokio_postgres::Client,
) -> Result<Option<crate::domain::models::user::User>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, email, password_hash, first_name, last_name, created_at, created_by \
             FROM \"user\" WHERE email = $1 AND delete_flag = false",
            &[&email],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(
            crate::infrastructure::repositories::user::try_from_row(&row)?,
        )),
        None => Ok(None),
    }
}
