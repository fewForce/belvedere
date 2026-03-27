use sea_orm::{ConnectionTrait, Database, Schema};
// entity-forge:imports

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // dotenvy::dotenv().ok();
    //
    // let db_url = std::env::var("DATABASE_URL")
    //     .expect("DATABASE_URL must be set in .env");
    //
    // let db = Database::connect(&db_url).await?;
    //
    // let builder = db.get_database_backend();
    // let schema  = Schema::new(builder);
    //
    // // entity-forge:create-tables
    //
    // println!("All tables created successfully.");

    peach::run_verbosity(0);

    Ok(())
}