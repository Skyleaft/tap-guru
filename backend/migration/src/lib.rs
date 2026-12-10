pub use sea_orm_migration::prelude::*;

mod m20261209_000001_init_schema;
mod m20261210_000002_add_working_days;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261209_000001_init_schema::Migration),
            Box::new(m20261210_000002_add_working_days::Migration),
        ]
    }
}
