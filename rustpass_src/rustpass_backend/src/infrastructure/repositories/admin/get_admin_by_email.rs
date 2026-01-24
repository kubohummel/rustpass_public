use tokio_postgres::Error;

pub async fn get_admin_by_email(
    email: &str,
    client: &tokio_postgres::Client,
) -> Result<Option<crate::domain::models::admin::Admin>, Error> {
    let row = client
        .query_opt(
            "SELECT id, realm_id, role_id, email, password_hash, first_name, last_name, created_at \
             FROM \"admin\" WHERE email = $1 AND delete_flag = false",
            &[&email],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(
            crate::infrastructure::repositories::admin::try_from_row(&row)?,
        )),
        None => Ok(None),
    }
}
