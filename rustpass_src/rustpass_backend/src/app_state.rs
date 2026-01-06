use deadpool_postgres::Pool;

#[derive(Clone, Debug)]
pub struct AppState {
    pub pool: Pool,
}
