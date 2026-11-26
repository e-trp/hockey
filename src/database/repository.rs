use diesel::ConnectionResult;
use diesel::sqlite::SqliteConnection;
use diesel_async::AsyncConnection;
use diesel_async::sync_connection_wrapper::SyncConnectionWrapper;

pub struct Database {
    connection: SyncConnectionWrapper<SqliteConnection>,
}

impl Database {
    pub async fn new(database_url: &str) -> ConnectionResult<Self> {
        let connection = SyncConnectionWrapper::<SqliteConnection>::establish(database_url).await?;
        Ok(Self { connection })
    }

    pub fn connection(&mut self) -> &mut SyncConnectionWrapper<SqliteConnection> {
        &mut self.connection
    }
}
