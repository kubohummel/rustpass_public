use crate::domain::models::redirect_url::redirect_url::RedirectUrl;
use crate::infrastructure::dtos::redirect_url::create_redirect_url_dto::CreateRedirectUrlDto;
use tokio_postgres::{Error, Row};
use uuid::Uuid;

pub async fn get_redirect_url(
    id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Option<RedirectUrl>, Error> {
    let row = client
        .query_opt(
            "SELECT id, client_id, url \
             FROM redirect_url WHERE id = $1",
            &[&id],
        )
        .await?;

    match row {
        Some(row) => Ok(Some(try_from_row(&row)?)),
        None => Ok(None),
    }
}

pub async fn get_redirect_urls_by_client(
    client_id: Uuid,
    client: &tokio_postgres::Client,
) -> Result<Vec<RedirectUrl>, Error> {
    let rows = client
        .query(
            "SELECT id, client_id, url \
             FROM redirect_url WHERE client_id = $1",
            &[&client_id],
        )
        .await?;

    let mut redirect_urls = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        redirect_urls.push(try_from_row(row)?);
    }
    Ok(redirect_urls)
}

pub async fn create_redirect_url(
    redirect_url: CreateRedirectUrlDto,
    client: &tokio_postgres::Client,
) -> Result<RedirectUrl, Error> {
    let row = client
        .query_one(
            "INSERT INTO redirect_url (client_id, url) \
             VALUES ($1, $2) \
             RETURNING id, client_id, url",
            &[&redirect_url.client_id, &redirect_url.url],
        )
        .await?;

    try_from_row(&row)
}

pub async fn delete_redirect_url(id: Uuid, client: &tokio_postgres::Client) -> Result<(), Error> {
    client
        .execute("DELETE FROM redirect_url WHERE id = $1", &[&id])
        .await?;
    Ok(())
}

fn try_from_row(row: &Row) -> Result<RedirectUrl, Error> {
    Ok(RedirectUrl {
        id: row.try_get("id")?,
        client_id: row.try_get("client_id")?,
        url: row.try_get("url")?,
    })
}
