//! Testes de integração da API REST e WebSocket sobre o compêndio de fixture.

use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use futures_util::StreamExt;
use http_body_util::BodyExt;
use rpg_server::{AppState, app, db};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;
use tower::ServiceExt;

const PW: &str = "senha-forte-123";

/// Fixture mínimo, com um antecedente e uma criatura acrescentados em código.
fn compendium() -> &'static rpg_rules::content::Compendium {
    static COMP: LazyLock<rpg_rules::content::Compendium> = LazyLock::new(build_compendium);
    &COMP
}

fn build_compendium() -> rpg_rules::content::Compendium {
    let mut comp = rpg_content::from_dir(Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../rules/tests/fixtures/mini"
    )))
    .expect("fixture carrega");
    comp.backgrounds.insert(
        "soldado".into(),
        serde_json::from_value(json!({
            "id": "soldado",
            "name": "Soldado",
            "abilities": ["for", "des", "con"],
            "feat": "defesa",
            "skills": ["atletismo", "intimidacao"],
            "tool": {"kind": "tool_prof", "id": "ferramentas-de-carpinteiro"},
            "equipment_a": [],
            "a_gold_pc": 0,
            "b_gold_pc": 0
        }))
        .expect("antecedente"),
    );
    comp.creatures.insert(
        "lobo".into(),
        serde_json::from_value(json!({
            "id": "lobo",
            "name": "Lobo",
            "size": "medio",
            "ctype": "Fera",
            "ac": 13,
            "hp_avg": 11,
            "hp_dice": "2d8+2",
            "speed_text": "12 m",
            "abilities": [12, 15, 12, 3, 12, 6],
            "cr": "1/4",
            "page": 1
        }))
        .expect("criatura"),
    );
    comp
}

async fn setup() -> Router {
    let pool = db::open_memory().await.expect("banco em memória");
    let state = AppState::new(pool, compendium(), true).expect("estado");
    app(state, Path::new("/nao-existe"))
}

async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = match body {
        Some(v) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string())),
        None => req.body(Body::empty()),
    }
    .expect("requisição válida");
    let resp = app.clone().oneshot(req).await.expect("serviço responde");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.expect("corpo").to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json)
}

async fn register(app: &Router, user: &str) -> String {
    let (s, body) = call(
        app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({"username": user, "password": PW})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{body}");
    body["token"].as_str().expect("token").to_string()
}

fn barbarian(name: &str) -> Value {
    json!({
        "schema_version": 1,
        "name": name,
        "alignment": null,
        "appearance": "",
        "notes": "",
        "species": {"id": "humano", "lineage": null, "size": "medio"},
        "background": {"id": "soldado", "bonuses": {"for": 2, "con": 1}},
        "ability_method": "standard",
        "base_scores": [15, 14, 13, 12, 10, 8],
        "classes": [{"class_id": "barbaro", "level": 3, "subclass_id": "barbaro.berserker", "hp": [{"kind": "fixed"}, {"kind": "fixed"}]}],
        "choices": {"barbaro.pericias": ["percepcao", "intuicao"]},
        "feats": [],
        "spells": [],
        "starting_equipment": {"class": "a", "background": "a"},
        "weapon_masteries": []
    })
}

async fn criar(app: &Router, token: &str, name: &str) -> String {
    let (s, body) = call(
        app,
        Method::POST,
        "/api/characters",
        Some(token),
        Some(json!({"build": barbarian(name)})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{body}");
    body["id"].as_str().expect("id").to_string()
}

async fn mesa(app: &Router, gm: &str, jogadores: &[&str]) -> String {
    let (s, camp) = call(
        app,
        Method::POST,
        "/api/campaigns",
        Some(gm),
        Some(json!({"name": "Teste"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{camp}");
    let id = camp["id"].as_str().expect("id da mesa").to_string();
    let (_, detail) = call(
        app,
        Method::GET,
        &format!("/api/campaigns/{id}"),
        Some(gm),
        None,
    )
    .await;
    let code = detail["invite_code"].as_str().expect("código").to_string();
    for j in jogadores {
        let (s, body) = call(
            app,
            Method::POST,
            "/api/campaigns/join",
            Some(j),
            Some(json!({"invite_code": code})),
        )
        .await;
        assert!(s.is_success(), "{body}");
    }
    id
}

async fn vincular(app: &Router, token: &str, personagem: &str, camp: &str) {
    let (s, body) = call(
        app,
        Method::PUT,
        &format!("/api/characters/{personagem}/campaign"),
        Some(token),
        Some(json!({"campaign_id": camp})),
    )
    .await;
    assert!(s.is_success(), "{body}");
}

#[tokio::test]
async fn auth_registra_loga_e_recusa_usuario_repetido() {
    let app = setup().await;
    let token = register(&app, "jogador").await;

    let (s, body) = call(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({"username": "jogador", "password": PW})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{body}");

    let (s, me) = call(&app, Method::GET, "/api/me", Some(&token), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["username"], "jogador");

    let (s, _) = call(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({"username": "jogador", "password": PW})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn personagem_valido_nasce_com_pv_cheios_e_build_invalido_retorna_422() {
    let app = setup().await;
    let token = register(&app, "jogador").await;

    let (s, sheet) = call(
        &app,
        Method::POST,
        "/api/characters",
        Some(&token),
        Some(json!({"build": barbarian("Bran")})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{sheet}");
    assert_eq!(sheet["state"]["hp_current"], sheet["hp_max"]);

    let mut bad = barbarian("Ruim");
    bad["base_scores"] = json!([15, 15, 15, 15, 8, 8]);
    let (s, body) = call(
        &app,
        Method::POST,
        "/api/characters",
        Some(&token),
        Some(json!({"build": bad})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(!body["issues"].as_array().expect("issues").is_empty());
}

#[tokio::test]
async fn mesa_limita_visao_do_jogador_e_permissoes_de_acao() {
    let app = setup().await;
    let gm = register(&app, "mestre").await;
    let p1 = register(&app, "jogador").await;
    let p2 = register(&app, "jogador2").await;
    let camp = mesa(&app, &gm, &[&p1, &p2]).await;
    let id1 = criar(&app, &p1, "Bran").await;
    let id2 = criar(&app, &p2, "Lyra").await;
    vincular(&app, &p1, &id1, &camp).await;
    vincular(&app, &p2, &id2, &camp).await;

    let (s, b) = call(
        &app,
        Method::GET,
        &format!("/api/characters/{id1}"),
        Some(&p2),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert!(b.get("summary").is_some() && b.get("full").is_none());

    let (s, b) = call(
        &app,
        Method::GET,
        &format!("/api/characters/{id1}"),
        Some(&p1),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert!(b.get("full").is_some());

    let actions = format!("/api/characters/{id1}/actions");
    let dano = json!({"action": {"type": "damage", "amount": 3, "dtype": null, "critical": false}});
    let (s, _) = call(&app, Method::POST, &actions, Some(&p2), Some(dano)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    let cura = json!({"action": {"type": "heal", "amount": 2}, "source_character_id": id2});
    let (s, b) = call(&app, Method::POST, &actions, Some(&p2), Some(cura)).await;
    assert_eq!(s, StatusCode::OK, "{b}");

    let (s, _) = call(
        &app,
        Method::PUT,
        &format!("/api/characters/{id1}/build"),
        Some(&p1),
        Some(json!({"version": 999, "build": barbarian("Bran")})),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn websocket_envia_personagem_ao_dono_apos_dano_do_mestre() {
    let app = setup().await;
    let gm = register(&app, "mestre").await;
    let p1 = register(&app, "jogador").await;
    let camp = mesa(&app, &gm, &[&p1]).await;
    let id1 = criar(&app, &p1, "Bran").await;
    vincular(&app, &p1, &id1, &camp).await;

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("porta livre");
    let addr = listener.local_addr().expect("endereço");
    let server_app = app.clone();
    tokio::spawn(async move { axum::serve(listener, server_app).await.expect("servidor") });

    let url = format!("ws://{addr}/api/ws?token={p1}");
    let (mut ws, _) = tokio_tungstenite::connect_async(url)
        .await
        .expect("conecta");
    tokio::time::sleep(Duration::from_millis(100)).await;

    let dano =
        json!({"action": {"type": "damage", "amount": 10, "dtype": "cortante", "critical": false}});
    let (s, b) = call(
        &app,
        Method::POST,
        &format!("/api/characters/{id1}/actions"),
        Some(&gm),
        Some(dano),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");

    let msg = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Message::Text(t) = ws
                .next()
                .await
                .expect("conexão aberta")
                .expect("quadro válido")
            {
                let v: Value = serde_json::from_str(&t.to_string()).expect("json");
                if v["type"] == "character" {
                    return v;
                }
            }
        }
    })
    .await
    .expect("evento chega a tempo");
    assert_eq!(msg["type"], "character");
    // Sem o id, o cliente não sabe qual ficha atualizar.
    assert_eq!(msg["id"], id1.as_str());
    assert_eq!(msg["full"]["id"], id1.as_str());
}

#[tokio::test]
async fn combate_oculta_pv_de_npcs_e_next_expira_condicao() {
    let app = setup().await;
    let gm = register(&app, "mestre").await;
    let p1 = register(&app, "jogador").await;
    let camp = mesa(&app, &gm, &[&p1]).await;
    let id1 = criar(&app, &p1, "Bran").await;
    vincular(&app, &p1, &id1, &camp).await;

    let cond =
        json!({"action": {"type": "apply_condition", "condition_id": "envenenado", "rounds": 1}});
    let (s, b) = call(
        &app,
        Method::POST,
        &format!("/api/characters/{id1}/actions"),
        Some(&gm),
        Some(cond),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");

    let comb = format!("/api/campaigns/{camp}/combat/actions");
    for acao in [
        json!({"type": "start"}),
        json!({"type": "add_character", "character_id": id1}),
        json!({"type": "add_creature", "creature_id": "lobo", "count": 2}),
    ] {
        let (s, b) = call(&app, Method::POST, &comb, Some(&gm), Some(acao)).await;
        assert!(s.is_success(), "{b}");
    }

    let (_, view) = call(
        &app,
        Method::GET,
        &format!("/api/campaigns/{camp}/combat"),
        Some(&gm),
        None,
    )
    .await;
    let uid = |nome: &str| -> String {
        view["combatants"]
            .as_array()
            .expect("combatentes")
            .iter()
            .find(|c| c["name"] == nome)
            .unwrap_or_else(|| panic!("{nome} na ordem"))["uid"]
            .as_str()
            .expect("uid")
            .to_string()
    };
    let (bran, lobo1, lobo2) = (uid("Bran"), uid("Lobo 1"), uid("Lobo 2"));
    for (u, v) in [(&bran, 20), (&lobo1, 10), (&lobo2, 5)] {
        let (s, b) = call(
            &app,
            Method::POST,
            &comb,
            Some(&gm),
            Some(json!({"type": "set_initiative", "uid": u, "value": v})),
        )
        .await;
        assert!(s.is_success(), "{b}");
    }
    let (s, b) = call(
        &app,
        Method::POST,
        &comb,
        Some(&gm),
        Some(json!({"type": "npc_damage", "uid": lobo1, "amount": 3})),
    )
    .await;
    assert!(s.is_success(), "{b}");

    let (s, view) = call(
        &app,
        Method::GET,
        &format!("/api/campaigns/{camp}/combat"),
        Some(&p1),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let lobo = view["combatants"]
        .as_array()
        .expect("combatentes")
        .iter()
        .find(|c| c["name"] == "Lobo 1")
        .expect("Lobo 1 visível ao jogador");
    assert!(lobo["hp"].is_null(), "jogador não vê PV de NPC");
    assert_eq!(lobo["status"], "Ferido");

    for _ in 0..2 {
        let (s, b) = call(
            &app,
            Method::POST,
            &comb,
            Some(&gm),
            Some(json!({"type": "next"})),
        )
        .await;
        assert!(s.is_success(), "{b}");
    }
    let (_, sheet) = call(
        &app,
        Method::GET,
        &format!("/api/characters/{id1}"),
        Some(&gm),
        None,
    )
    .await;
    assert_eq!(
        sheet["full"]["state"]["conditions"]
            .as_array()
            .expect("condições")
            .len(),
        1
    );

    let (s, b) = call(
        &app,
        Method::POST,
        &comb,
        Some(&gm),
        Some(json!({"type": "next"})),
    )
    .await;
    assert!(s.is_success(), "{b}");
    let (_, sheet) = call(
        &app,
        Method::GET,
        &format!("/api/characters/{id1}"),
        Some(&gm),
        None,
    )
    .await;
    assert!(
        sheet["full"]["state"]["conditions"]
            .as_array()
            .expect("condições")
            .is_empty()
    );
}

/// Jogador pode rolar a própria iniciativa (não só digitar), mas não a de outro combatente;
/// o valor gravado é um d20 + o bônus de Iniciativa salvo quando o personagem entrou no combate.
#[tokio::test]
async fn jogador_rola_a_propria_iniciativa_mas_nao_a_de_outro() {
    let app = setup().await;
    let gm = register(&app, "mestre2").await;
    let p1 = register(&app, "jogador1").await;
    let p2 = register(&app, "jogador2").await;
    let camp = mesa(&app, &gm, &[&p1, &p2]).await;
    let id1 = criar(&app, &p1, "Aria").await;
    let id2 = criar(&app, &p2, "Bram").await;
    vincular(&app, &p1, &id1, &camp).await;
    vincular(&app, &p2, &id2, &camp).await;

    let comb = format!("/api/campaigns/{camp}/combat/actions");
    for acao in [
        json!({"type": "start"}),
        json!({"type": "add_character", "character_id": id1}),
        json!({"type": "add_character", "character_id": id2}),
    ] {
        let (s, b) = call(&app, Method::POST, &comb, Some(&gm), Some(acao)).await;
        assert!(s.is_success(), "{b}");
    }

    let (_, view) = call(
        &app,
        Method::GET,
        &format!("/api/campaigns/{camp}/combat"),
        Some(&gm),
        None,
    )
    .await;
    let uid = |nome: &str| -> String {
        view["combatants"]
            .as_array()
            .expect("combatentes")
            .iter()
            .find(|c| c["name"] == nome)
            .unwrap_or_else(|| panic!("{nome} na ordem"))["uid"]
            .as_str()
            .expect("uid")
            .to_string()
    };
    let (aria, bram) = (uid("Aria"), uid("Bram"));

    // Aria rola a própria iniciativa: 200 e o valor fica preenchido.
    let (s, b) = call(
        &app,
        Method::POST,
        &comb,
        Some(&p1),
        Some(json!({"type": "roll_initiative", "uids": [aria], "all_npcs": false})),
    )
    .await;
    assert!(s.is_success(), "{b}");
    let (_, view) = call(
        &app,
        Method::GET,
        &format!("/api/campaigns/{camp}/combat"),
        Some(&gm),
        None,
    )
    .await;
    let aria_init = view["combatants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["uid"] == aria)
        .unwrap()["initiative"]
        .as_i64();
    assert!(
        aria_init.is_some(),
        "iniciativa de Aria deveria estar definida"
    );

    // Aria tentando rolar a iniciativa de Bram: 403.
    let (s, _) = call(
        &app,
        Method::POST,
        &comb,
        Some(&p1),
        Some(json!({"type": "roll_initiative", "uids": [bram], "all_npcs": false})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Jogador não pode rolar "todos os NPCs" (nem existe NPC aqui, mas a ação já é negada).
    let (s, _) = call(
        &app,
        Method::POST,
        &comb,
        Some(&p1),
        Some(json!({"type": "roll_initiative", "uids": null, "all_npcs": true})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn usuario_local_persiste_e_nao_aceita_login_por_senha() {
    let pool = db::open_memory().await.expect("banco em memória");
    let state = AppState::new(pool, compendium(), true).expect("estado");
    let app = rpg_server::api(state.clone());

    let first = rpg_server::local::local_session(&state)
        .await
        .expect("primeira sessão");
    let (s, camp) = call(
        &app,
        Method::POST,
        "/api/campaigns",
        Some(&first.token),
        Some(json!({"name": "Mesa local"})),
    )
    .await;
    assert!(s.is_success(), "{s}: {camp}");

    // Reabrir o app devolve o mesmo usuário, com os mesmos dados.
    let second = rpg_server::local::local_session(&state)
        .await
        .expect("segunda sessão");
    assert_eq!(first.user.id, second.user.id);
    let (s, list) = call(
        &app,
        Method::GET,
        "/api/campaigns",
        Some(&second.token),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(list.as_array().map(Vec::len), Some(1));

    for password in ["!", "", PW] {
        let (s, _) = call(
            &app,
            Method::POST,
            "/api/auth/login",
            None,
            Some(json!({"username": second.user.username, "password": password})),
        )
        .await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn mesa_e_avisada_quando_uma_ficha_entra_sai_ou_e_excluida() {
    let app = setup().await;
    let gm = register(&app, "mestre").await;
    let p1 = register(&app, "jogador").await;
    let camp = mesa(&app, &gm, &[&p1]).await;
    let id1 = criar(&app, &p1, "Bran").await;

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("porta livre");
    let addr = listener.local_addr().expect("endereço");
    let server_app = app.clone();
    tokio::spawn(async move { axum::serve(listener, server_app).await.expect("servidor") });
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/api/ws?token={gm}"))
        .await
        .expect("conecta");
    tokio::time::sleep(Duration::from_millis(100)).await;

    let link = format!("/api/characters/{id1}/campaign");
    let steps = [
        (
            Method::PUT,
            link.clone(),
            Some(json!({"campaign_id": camp})),
        ),
        (
            Method::PUT,
            link.clone(),
            Some(json!({"campaign_id": null})),
        ),
        (Method::PUT, link, Some(json!({"campaign_id": camp}))),
        (Method::DELETE, format!("/api/characters/{id1}"), None),
    ];
    for (method, uri, body) in steps {
        let step = format!("{method} {body:?}");
        let (s, b) = call(&app, method, &uri, Some(&p1), body).await;
        assert!(s.is_success(), "{step}: {b}");
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let msg = ws.next().await.expect("conexão aberta").expect("mensagem");
                let Message::Text(text) = msg else { continue };
                let msg: Value = serde_json::from_str(&text).expect("json");
                if msg["type"] == "campaign" && msg["campaign_id"] == camp.as_str() {
                    break;
                }
            }
        })
        .await
        .unwrap_or_else(|_| panic!("mesa não foi avisada: {step}"));
    }
}

/// Regressão: duas pessoas agindo ao mesmo tempo. Precisa de banco em arquivo, com várias
/// conexões; o banco em memória tem uma só e serializa tudo.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn acoes_simultaneas_sao_todas_aplicadas() {
    const HITS: i64 = 12;
    let dir = tempfile::tempdir().expect("pasta temporária");
    let pool = db::open_file(&dir.path().join("mesa.db"))
        .await
        .expect("banco em arquivo");
    let state = AppState::new(pool.clone(), compendium(), true).expect("estado");
    let app = app(state, Path::new("/nao-existe"));
    let token = register(&app, "jogador").await;
    let id = criar(&app, &token, "Bran").await;
    let uri = format!("/api/characters/{id}");
    let (_, before) = call(&app, Method::GET, &uri, Some(&token), None).await;

    let hits: Vec<_> = (0..HITS)
        .map(|_| {
            let (app, token, uri) = (app.clone(), token.clone(), format!("{uri}/actions"));
            tokio::spawn(async move {
                let body = json!({"action": {"type": "damage", "amount": 1, "dtype": null, "critical": false}});
                call(&app, Method::POST, &uri, Some(&token), Some(body)).await
            })
        })
        .collect();
    for hit in hits {
        let (s, body) = hit.await.expect("tarefa");
        assert!(s.is_success(), "{s}: {body}");
    }

    let (_, after) = call(&app, Method::GET, &uri, Some(&token), None).await;
    let hp = |v: &Value| v["full"]["state"]["hp_current"].as_i64().expect("PV");
    assert_eq!(hp(&after), hp(&before) - HITS);
    pool.close().await;
}

#[tokio::test]
async fn personagem_trazido_de_outro_servidor_mantem_o_estado() {
    let origem = setup().await;
    let dono = register(&origem, "dono").await;
    let id = criar(&origem, &dono, "Viajante").await;
    for action in [
        json!({"type": "damage", "amount": 5, "dtype": null, "critical": false, "source": null}),
        json!({"type": "set_currency", "currency": {"pc": 1, "pp": 2, "pe": 0, "po": 30, "pl": 0}}),
    ] {
        let (s, body) = call(
            &origem,
            Method::POST,
            &format!("/api/characters/{id}/actions"),
            Some(&dono),
            Some(json!({"action": action})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{body}");
    }
    let uri = format!("/api/characters/{id}");
    let (_, view) = call(&origem, Method::GET, &uri, Some(&dono), None).await;
    let full = &view["full"];

    let destino = setup().await;
    let visitante = register(&destino, "visitante").await;
    let (s, copia) = call(
        &destino,
        Method::POST,
        "/api/characters",
        Some(&visitante),
        Some(json!({"build": full["build"], "state": full["state"]})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{copia}");
    assert_ne!(copia["id"], full["id"]);
    for campo in ["hp_current", "inventory", "currency", "journal"] {
        assert_eq!(copia["state"][campo], full["state"][campo], "{campo}");
    }

    // PV acima do máximo não passa.
    let mut adulterado = full["state"].clone();
    adulterado["hp_current"] = json!(9999);
    let (s, copia) = call(
        &destino,
        Method::POST,
        "/api/characters",
        Some(&visitante),
        Some(json!({"build": full["build"], "state": adulterado})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{copia}");
    assert_eq!(copia["state"]["hp_current"], copia["hp_max"]);

    // A cópia evolui e volta: o dono grava build e estado; o Mestre da mesa não pode trocar o estado.
    let mut build = full["build"].clone();
    build["name"] = json!("Viajante II");
    let mut state = full["state"].clone();
    state["hp_current"] = json!(3);
    let volta = json!({"version": view["version"], "build": build, "state": state});
    let gm = register(&origem, "mestre").await;
    let camp = mesa(&origem, &gm, &[&dono]).await;
    vincular(&origem, &dono, &id, &camp).await;
    let put = format!("{uri}/build");
    let (s, _) = call(&origem, Method::PUT, &put, Some(&gm), Some(volta.clone())).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, salvo) = call(&origem, Method::PUT, &put, Some(&dono), Some(volta)).await;
    assert_eq!(s, StatusCode::OK, "{salvo}");
    assert_eq!(salvo["full"]["build"]["name"], "Viajante II");
    assert_eq!(salvo["full"]["state"]["hp_current"], 3);
    assert_eq!(
        salvo["full"]["state"]["currency"],
        full["state"]["currency"]
    );
}

#[tokio::test]
async fn mestre_exclui_a_mesa_e_jogador_so_sai_dela() {
    let app = setup().await;
    let gm = register(&app, "mestre").await;
    let p1 = register(&app, "jogador").await;
    let p2 = register(&app, "outro").await;
    let camp = mesa(&app, &gm, &[&p1, &p2]).await;
    let id1 = criar(&app, &p1, "Bran").await;
    let id2 = criar(&app, &p2, "Kira").await;
    vincular(&app, &p1, &id1, &camp).await;
    vincular(&app, &p2, &id2, &camp).await;
    let uri = format!("/api/campaigns/{camp}");
    let chat = format!("{uri}/chat");
    let body = json!({"text": "oi", "visibility": "public"});
    let (s, _) = call(&app, Method::POST, &chat, Some(&p1), Some(body)).await;
    assert_eq!(s, StatusCode::CREATED);

    // Jogador não exclui a mesa nem tira outro jogador, mas sai sozinho.
    let (s, _) = call(&app, Method::DELETE, &uri, Some(&p1), None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (_, me1) = call(&app, Method::GET, "/api/me", Some(&p1), None).await;
    let (_, me2) = call(&app, Method::GET, "/api/me", Some(&p2), None).await;
    let member = |me: &Value| format!("{uri}/members/{}", me["id"].as_str().expect("id"));
    let (s, _) = call(&app, Method::DELETE, &member(&me2), Some(&p1), None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = call(&app, Method::DELETE, &member(&me1), Some(&p1), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = call(&app, Method::GET, &uri, Some(&p1), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, _) = call(&app, Method::DELETE, &uri, Some(&gm), None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = call(&app, Method::GET, &uri, Some(&gm), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    for (token, id) in [(&p1, &id1), (&p2, &id2)] {
        let sheet = format!("/api/characters/{id}");
        let (s, view) = call(&app, Method::GET, &sheet, Some(token), None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(view["campaign_id"], Value::Null);
    }
}
