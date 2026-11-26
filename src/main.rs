use hockey::config::AppConfig;
use hockey::database::repository::Database;
use hockey::services::traits::*;
use hockey::services::{KHLService, NHLService};

#[tokio::main]
async fn main() -> ServicetResult<()> {
    let config = AppConfig::build_from_yaml("config.yaml").unwrap();
    let database_path = config.database.path.unwrap();
    let _database = Database::new(&database_path);
    println!("Database: {database_path}");

    let nhl_service = NHLService::new();
    let data = nhl_service.standings().await?;
    println!("{:?}", data);

    let khl_service: KHLService = KHLService::new();
    let response = khl_service.standings().await;
    println!("{:?}", response);

    let response = khl_service.team(7u32).await;
    println!("{:?}", response);

    let response = khl_service.all_teams().await;
    println!("{:?}", response);

    let response = khl_service.player(29956).await;
    println!("{:?}", response);

    Ok(())
}
