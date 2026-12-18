//! Usuário local do app desktop: dono dos dados do próprio PC, sem cadastro nem senha.

use crate::{
    SharedState, auth,
    error::AppError,
    store,
    views::{AuthResponse, User},
};

const LOCAL_USER_ID: &str = "local";
/// Nome que os jogadores veem quando o dono do PC abre a sala.
const LOCAL_USERNAME: &str = "anfitriao";
/// Não é um hash argon2 válido: nenhuma senha confere, então ninguém entra nesta conta pela rede.
const NO_PASSWORD: &str = "!";

/// Abre uma sessão do usuário local, criando-o no primeiro uso.
///
/// Não há rota HTTP para isto: só quem embute o servidor no próprio processo pode chamar.
pub async fn local_session(state: &SharedState) -> Result<AuthResponse, AppError> {
    let mut conn = state.pool.acquire().await?;
    match store::insert_user(&mut conn, LOCAL_USER_ID, LOCAL_USERNAME, NO_PASSWORD).await {
        Ok(()) => {}
        Err(e) if store::is_unique_violation(&e) => {}
        Err(e) => return Err(e.into()),
    }
    let token = auth::create_session(&mut conn, LOCAL_USER_ID).await?;
    Ok(AuthResponse {
        token,
        user: User {
            id: LOCAL_USER_ID.into(),
            username: LOCAL_USERNAME.into(),
        },
    })
}
