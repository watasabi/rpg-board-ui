//! Abertura do pool SQLite e aplicação das migrações.

use std::{path::Path, str::FromStr};

use sqlx::{
    Sqlite, SqlitePool, Transaction,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};

/// Abre (criando se preciso) o banco de arquivo em modo WAL e aplica as migrações.
pub async fn open_file(path: &Path) -> anyhow::Result<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    Ok(pool)
}

/// Banco em memória para testes. Uma única conexão: cada conexão `sqlite::memory:`
/// é um banco separado.
pub async fn open_memory() -> anyhow::Result<SqlitePool> {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")?.foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_with(options)
        .await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    Ok(pool)
}

/// Inicia uma transação que vai gravar, já reservando a escrita.
///
/// Com o `BEGIN` comum, duas transações que leem e depois gravam ao mesmo tempo fazem o SQLite
/// recusar a segunda na hora ("database is locked"). Com `IMMEDIATE` ela espera a vez.
pub async fn begin_write(pool: &SqlitePool) -> sqlx::Result<Transaction<'static, Sqlite>> {
    pool.begin_with("BEGIN IMMEDIATE").await
}
