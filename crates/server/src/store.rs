//! Consultas SQLite. Cada função recebe uma conexão ou transação já aberta.

use chrono::{SecondsFormat, Utc};
use sqlx::{Row, SqliteConnection, sqlite::SqliteRow};

/// Carimbo UTC com milissegundos; ordena corretamente como texto.
pub fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.is_unique_violation())
}

pub struct UserRow {
    pub id: String,
    pub username: String,
    pub password_hash: String,
}

pub struct CampaignRow {
    pub id: String,
    pub name: String,
    pub gm_user_id: String,
    pub invite_code: String,
}

pub struct MembershipRow {
    pub id: String,
    pub name: String,
    pub role: String,
}

pub struct MemberRow {
    pub user_id: String,
    pub username: String,
    pub role: String,
}

pub struct CharRow {
    pub id: String,
    pub owner_user_id: String,
    pub campaign_id: Option<String>,
    pub name: String,
    pub build_json: String,
    pub state_json: String,
    pub version: i64,
}

pub struct ChatRow {
    pub id: i64,
    pub campaign_id: String,
    pub user_id: String,
    pub username: String,
    pub character_id: Option<String>,
    pub visibility: String,
    pub payload_json: String,
    pub created_at: String,
}

const CHAR_COLS: &str = "id, owner_user_id, campaign_id, name, build_json, state_json, version";
const CHAT_COLS: &str = "m.id, m.campaign_id, m.user_id, u.username, m.character_id, m.visibility, m.payload_json, m.created_at";

fn user_row(r: &SqliteRow) -> sqlx::Result<UserRow> {
    Ok(UserRow {
        id: r.try_get("id")?,
        username: r.try_get("username")?,
        password_hash: r.try_get("password_hash")?,
    })
}

fn campaign_row(r: &SqliteRow) -> sqlx::Result<CampaignRow> {
    Ok(CampaignRow {
        id: r.try_get("id")?,
        name: r.try_get("name")?,
        gm_user_id: r.try_get("gm_user_id")?,
        invite_code: r.try_get("invite_code")?,
    })
}

fn membership_row(r: &SqliteRow) -> sqlx::Result<MembershipRow> {
    Ok(MembershipRow {
        id: r.try_get("id")?,
        name: r.try_get("name")?,
        role: r.try_get("role")?,
    })
}

fn member_row(r: &SqliteRow) -> sqlx::Result<MemberRow> {
    Ok(MemberRow {
        user_id: r.try_get("user_id")?,
        username: r.try_get("username")?,
        role: r.try_get("role")?,
    })
}

fn char_row(r: &SqliteRow) -> sqlx::Result<CharRow> {
    Ok(CharRow {
        id: r.try_get("id")?,
        owner_user_id: r.try_get("owner_user_id")?,
        campaign_id: r.try_get("campaign_id")?,
        name: r.try_get("name")?,
        build_json: r.try_get("build_json")?,
        state_json: r.try_get("state_json")?,
        version: r.try_get("version")?,
    })
}

fn chat_row(r: &SqliteRow) -> sqlx::Result<ChatRow> {
    Ok(ChatRow {
        id: r.try_get("id")?,
        campaign_id: r.try_get("campaign_id")?,
        user_id: r.try_get("user_id")?,
        username: r.try_get("username")?,
        character_id: r.try_get("character_id")?,
        visibility: r.try_get("visibility")?,
        payload_json: r.try_get("payload_json")?,
        created_at: r.try_get("created_at")?,
    })
}

// ---------- usuários e sessões ----------

pub async fn insert_user(
    conn: &mut SqliteConnection,
    id: &str,
    username: &str,
    password_hash: &str,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO users (id, username, password_hash, created_at) VALUES (?, ?, ?, ?)")
        .bind(id)
        .bind(username)
        .bind(password_hash)
        .bind(now())
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn user_by_username(
    conn: &mut SqliteConnection,
    username: &str,
) -> sqlx::Result<Option<UserRow>> {
    let row = sqlx::query("SELECT id, username, password_hash FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(user_row).transpose()
}

pub async fn user_by_token(
    conn: &mut SqliteConnection,
    token_hash: &str,
    now: &str,
) -> sqlx::Result<Option<(String, String)>> {
    let row = sqlx::query(
        "SELECT u.id, u.username FROM auth_tokens t JOIN users u ON u.id = t.user_id \
         WHERE t.token_hash = ? AND t.expires_at > ?",
    )
    .bind(token_hash)
    .bind(now)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        Some(r) => Ok(Some((r.try_get("id")?, r.try_get("username")?))),
        None => Ok(None),
    }
}

pub async fn insert_token(
    conn: &mut SqliteConnection,
    token_hash: &str,
    user_id: &str,
    expires_at: &str,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO auth_tokens (token_hash, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(token_hash)
        .bind(user_id)
        .bind(expires_at)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn delete_token(conn: &mut SqliteConnection, token_hash: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM auth_tokens WHERE token_hash = ?")
        .bind(token_hash)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

// ---------- campanhas ----------

pub async fn insert_campaign(
    conn: &mut SqliteConnection,
    id: &str,
    name: &str,
    gm_user_id: &str,
    invite_code: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO campaigns (id, name, gm_user_id, invite_code, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(name)
    .bind(gm_user_id)
    .bind(invite_code)
    .bind(now())
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn campaign(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<Option<CampaignRow>> {
    let row = sqlx::query("SELECT id, name, gm_user_id, invite_code FROM campaigns WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(campaign_row).transpose()
}

pub async fn campaign_by_invite(
    conn: &mut SqliteConnection,
    code: &str,
) -> sqlx::Result<Option<CampaignRow>> {
    let row = sqlx::query(
        "SELECT id, name, gm_user_id, invite_code FROM campaigns WHERE invite_code = ?",
    )
    .bind(code)
    .fetch_optional(&mut *conn)
    .await?;
    row.as_ref().map(campaign_row).transpose()
}

pub async fn set_invite_code(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    code: &str,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE campaigns SET invite_code = ? WHERE id = ?")
        .bind(code)
        .bind(campaign_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn member_role(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    user_id: &str,
) -> sqlx::Result<Option<String>> {
    let row =
        sqlx::query("SELECT role FROM campaign_members WHERE campaign_id = ? AND user_id = ?")
            .bind(campaign_id)
            .bind(user_id)
            .fetch_optional(&mut *conn)
            .await?;
    row.map(|r| r.try_get("role")).transpose()
}

pub async fn insert_member(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    user_id: &str,
    role: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO campaign_members (campaign_id, user_id, role) VALUES (?, ?, ?) \
         ON CONFLICT(campaign_id, user_id) DO NOTHING",
    )
    .bind(campaign_id)
    .bind(user_id)
    .bind(role)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn delete_member(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    user_id: &str,
) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM campaign_members WHERE campaign_id = ? AND user_id = ?")
        .bind(campaign_id)
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn members(
    conn: &mut SqliteConnection,
    campaign_id: &str,
) -> sqlx::Result<Vec<MemberRow>> {
    let rows = sqlx::query(
        "SELECT m.user_id, u.username, m.role FROM campaign_members m \
         JOIN users u ON u.id = m.user_id WHERE m.campaign_id = ? \
         ORDER BY CASE m.role WHEN 'gm' THEN 0 ELSE 1 END, u.username",
    )
    .bind(campaign_id)
    .fetch_all(&mut *conn)
    .await?;
    rows.iter().map(member_row).collect()
}

pub async fn campaigns_of_user(
    conn: &mut SqliteConnection,
    user_id: &str,
) -> sqlx::Result<Vec<MembershipRow>> {
    let rows = sqlx::query(
        "SELECT c.id, c.name, m.role FROM campaign_members m \
         JOIN campaigns c ON c.id = m.campaign_id WHERE m.user_id = ? ORDER BY c.name",
    )
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await?;
    rows.iter().map(membership_row).collect()
}

// ---------- personagens ----------

pub async fn character(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<Option<CharRow>> {
    let row = sqlx::query(&format!("SELECT {CHAR_COLS} FROM characters WHERE id = ?"))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(char_row).transpose()
}

pub async fn characters_owned(
    conn: &mut SqliteConnection,
    user_id: &str,
) -> sqlx::Result<Vec<CharRow>> {
    let rows = sqlx::query(&format!(
        "SELECT {CHAR_COLS} FROM characters WHERE owner_user_id = ? ORDER BY name"
    ))
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await?;
    rows.iter().map(char_row).collect()
}

/// Personagens de outros jogadores nas mesas do usuário.
pub async fn characters_of_campaigns(
    conn: &mut SqliteConnection,
    user_id: &str,
) -> sqlx::Result<Vec<CharRow>> {
    let rows = sqlx::query(
        "SELECT c.id, c.owner_user_id, c.campaign_id, c.name, c.build_json, c.state_json, c.version \
         FROM characters c JOIN campaign_members m ON m.campaign_id = c.campaign_id \
         WHERE m.user_id = ? AND c.owner_user_id <> ? ORDER BY c.name",
    )
    .bind(user_id)
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await?;
    rows.iter().map(char_row).collect()
}

pub async fn characters_in_campaign(
    conn: &mut SqliteConnection,
    campaign_id: &str,
) -> sqlx::Result<Vec<CharRow>> {
    let rows = sqlx::query(&format!(
        "SELECT {CHAR_COLS} FROM characters WHERE campaign_id = ? ORDER BY name"
    ))
    .bind(campaign_id)
    .fetch_all(&mut *conn)
    .await?;
    rows.iter().map(char_row).collect()
}

pub async fn insert_character(conn: &mut SqliteConnection, row: &CharRow) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO characters (id, owner_user_id, campaign_id, name, build_json, state_json, version, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&row.id)
    .bind(&row.owner_user_id)
    .bind(row.campaign_id.as_deref())
    .bind(&row.name)
    .bind(&row.build_json)
    .bind(&row.state_json)
    .bind(row.version)
    .bind(now())
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Grava uma nova versão da ficha só se a versão no banco ainda for `expected_version`.
/// Devolve o número de linhas afetadas (0 = conflito).
pub async fn update_character_build(
    conn: &mut SqliteConnection,
    id: &str,
    expected_version: i64,
    name: &str,
    build_json: &str,
    state_json: &str,
    version: i64,
) -> sqlx::Result<u64> {
    let result = sqlx::query(
        "UPDATE characters SET name = ?, build_json = ?, state_json = ?, version = ?, updated_at = ? \
         WHERE id = ? AND version = ?",
    )
    .bind(name)
    .bind(build_json)
    .bind(state_json)
    .bind(version)
    .bind(now())
    .bind(id)
    .bind(expected_version)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

pub async fn update_character_state(
    conn: &mut SqliteConnection,
    id: &str,
    state_json: &str,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE characters SET state_json = ?, updated_at = ? WHERE id = ?")
        .bind(state_json)
        .bind(now())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn set_character_campaign(
    conn: &mut SqliteConnection,
    id: &str,
    campaign_id: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE characters SET campaign_id = ?, updated_at = ? WHERE id = ?")
        .bind(campaign_id)
        .bind(now())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn delete_character(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM characters WHERE id = ?")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn character_ids_of(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    user_id: &str,
) -> sqlx::Result<Vec<String>> {
    let rows = sqlx::query("SELECT id FROM characters WHERE campaign_id = ? AND owner_user_id = ?")
        .bind(campaign_id)
        .bind(user_id)
        .fetch_all(&mut *conn)
        .await?;
    rows.iter().map(|r| r.try_get("id")).collect()
}

pub async fn unlink_characters(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    user_id: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE characters SET campaign_id = NULL, updated_at = ? WHERE campaign_id = ? AND owner_user_id = ?",
    )
    .bind(now())
    .bind(campaign_id)
    .bind(user_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Exclui a mesa com membros, chat e combate. As fichas ficam com os donos, sem mesa.
pub async fn delete_campaign(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE characters SET campaign_id = NULL, updated_at = ? WHERE campaign_id = ?")
        .bind(now())
        .bind(id)
        .execute(&mut *conn)
        .await?;
    for sql in [
        "DELETE FROM chat_messages WHERE campaign_id = ?",
        "DELETE FROM combats WHERE campaign_id = ?",
        "DELETE FROM campaign_members WHERE campaign_id = ?",
        "DELETE FROM campaigns WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(&mut *conn).await?;
    }
    Ok(())
}

// ---------- combate ----------

pub async fn combat_json(
    conn: &mut SqliteConnection,
    campaign_id: &str,
) -> sqlx::Result<Option<String>> {
    let row = sqlx::query("SELECT data_json FROM combats WHERE campaign_id = ?")
        .bind(campaign_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(|r| r.try_get("data_json")).transpose()
}

pub async fn save_combat(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    data_json: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO combats (campaign_id, data_json, updated_at) VALUES (?, ?, ?) \
         ON CONFLICT(campaign_id) DO UPDATE SET data_json = excluded.data_json, updated_at = excluded.updated_at",
    )
    .bind(campaign_id)
    .bind(data_json)
    .bind(now())
    .execute(&mut *conn)
    .await?;
    Ok(())
}

// ---------- chat ----------

pub async fn insert_chat(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    user_id: &str,
    character_id: Option<&str>,
    visibility: &str,
    payload_json: &str,
) -> sqlx::Result<i64> {
    sqlx::query_scalar::<_, i64>(
        "INSERT INTO chat_messages (campaign_id, user_id, character_id, visibility, payload_json, created_at) \
         VALUES (?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(campaign_id)
    .bind(user_id)
    .bind(character_id)
    .bind(visibility)
    .bind(payload_json)
    .bind(now())
    .fetch_one(&mut *conn)
    .await
}

pub async fn chat_by_id(conn: &mut SqliteConnection, id: i64) -> sqlx::Result<Option<ChatRow>> {
    let row = sqlx::query(&format!(
        "SELECT {CHAT_COLS} FROM chat_messages m JOIN users u ON u.id = m.user_id WHERE m.id = ?"
    ))
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    row.as_ref().map(chat_row).transpose()
}

/// Página de mensagens, da mais nova para a mais antiga. `include_gm` libera as mensagens só do Mestre.
pub async fn chat_page(
    conn: &mut SqliteConnection,
    campaign_id: &str,
    before: Option<i64>,
    limit: i64,
    include_gm: bool,
) -> sqlx::Result<Vec<ChatRow>> {
    let rows = sqlx::query(&format!(
        "SELECT {CHAT_COLS} FROM chat_messages m JOIN users u ON u.id = m.user_id \
         WHERE m.campaign_id = ? AND (? IS NULL OR m.id < ?) AND (m.visibility = 'public' OR ?) \
         ORDER BY m.id DESC LIMIT ?"
    ))
    .bind(campaign_id)
    .bind(before)
    .bind(before)
    .bind(include_gm)
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    rows.iter().map(chat_row).collect()
}
