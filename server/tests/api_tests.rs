//! Tests d'intégration — API RTC Discord Clone
//!
//! ✅ AUTONOMES : les tests lancent leur propre serveur sur un port aléatoire.
//!    Plus besoin de lancer le serveur manuellement !
//!
//! Lance avec : cargo test -- --test-threads=1
//!
//! Pré-requis :
//!   - PostgreSQL lancé
//!   - DATABASE_URL dans .env pointant vers la base de données

use serde_json::{json, Value};
use std::sync::OnceLock;

// ============================================================
//  SERVEUR DE TEST — thread OS dédié (survit entre les tests)
// ============================================================

/// Port du serveur de test (initialisé une seule fois)
static TEST_PORT: OnceLock<u16> = OnceLock::new();

/// Lance le serveur dans un thread OS séparé avec son propre runtime tokio.
/// Retourne le port attribué. Appelé une seule fois grâce à OnceLock.
fn ensure_server() -> u16 {
    *TEST_PORT.get_or_init(|| {
        dotenvy::dotenv().ok();

        // Canal pour récupérer le port depuis le thread serveur
        let (tx, rx) = std::sync::mpsc::channel();

        // Thread OS dédié — ne sera jamais tué par la fin d'un test
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let pool = server::db::create_pool()
                    .await
                    .expect("❌ Failed to connect to PostgreSQL. Is DATABASE_URL set in .env?");

                server::db::test_connection(&pool)
                    .await
                    .expect("❌ Database connection test failed");

                server::db::assert_schema(&pool)
                    .await
                    .expect("❌ Schema mismatch: run migrations first!");

                let state = server::AppState {
                    db: pool,
                    auth_cfg: server::auth::AuthConfig::from_env(),
                };

                let app = server::build_app(state);

                // Port 0 → le système attribue un port libre
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                    .await
                    .expect("Failed to bind");

                let port = listener.local_addr().unwrap().port();
                tx.send(port).unwrap();

                println!("🧪 Test server running on port {}", port);
                axum::serve(listener, app).await.unwrap();
            });
        });

        // Attendre que le serveur démarre et envoie son port
        let port = rx
            .recv_timeout(std::time::Duration::from_secs(15))
            .expect("❌ Server did not start within 15 seconds");

        // Petit délai pour s'assurer que le listener est prêt
        std::thread::sleep(std::time::Duration::from_millis(300));
        port
    })
}

/// Retourne l'URL de base du serveur de test
fn base_url() -> String {
    format!("http://127.0.0.1:{}", ensure_server())
}

// ============================================================
//  HELPERS HTTP
// ============================================================

async fn post(path: &str, body: Value, token: Option<&str>) -> (u16, Value) {
    let url = format!("{}{}", base_url(), path);
    let client = reqwest::Client::new();
    let mut req = client.post(&url).json(&body);
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {}", t));
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    let json: Value = resp.json().await.unwrap_or(json!({}));
    (status, json)
}

async fn get(path: &str, token: Option<&str>) -> (u16, Value) {
    let url = format!("{}{}", base_url(), path);
    let client = reqwest::Client::new();
    let mut req = client.get(&url);
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {}", t));
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    let json: Value = resp.json().await.unwrap_or(json!({}));
    (status, json)
}

async fn put(path: &str, body: Value, token: &str) -> (u16, Value) {
    let url = format!("{}{}", base_url(), path);
    let client = reqwest::Client::new();
    let resp = client
        .put(&url)
        .json(&body)
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let json: Value = resp.json().await.unwrap_or(json!({}));
    (status, json)
}

async fn delete(path: &str, token: &str) -> u16 {
    let url = format!("{}{}", base_url(), path);
    let client = reqwest::Client::new();
    let resp = client
        .delete(&url)
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();
    resp.status().as_u16()
}

async fn create_user(prefix: &str) -> (String, String) {
    let ts = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let email = format!("{}_{ts}@test.com", prefix);
    let username = format!("{}_{ts}", prefix);

    let (status, body) = post(
        "/auth/register",
        json!({
            "username": username,
            "email": email,
            "password": "testpass123"
        }),
        None,
    )
    .await;

    assert!(
        status == 201 || status == 200,
        "Register failed ({}): {:?}",
        status,
        body
    );
    let token = body["token"].as_str().unwrap().to_string();
    (token, email)
}

// ============================================================
//  TESTS — HEALTH
// ============================================================

#[tokio::test]
async fn t01_health() {
    let (status, body) = get("/health", None).await;
    assert_eq!(status, 200);
    assert_eq!(body["status"], "ok");
}

// ============================================================
//  TESTS — AUTH
// ============================================================

#[tokio::test]
async fn t02_register_and_login() {
    let ts = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let email = format!("reg_{ts}@test.com");

    let (status, body) = post(
        "/auth/register",
        json!({
            "username": format!("reg_{ts}"),
            "email": &email,
            "password": "testpass"
        }),
        None,
    )
    .await;
    assert_eq!(status, 201, "Register: {:?}", body);
    assert!(body["token"].is_string());
    assert_eq!(body["user"]["email"], email);

    let (status, body) = post(
        "/auth/login",
        json!({"email": &email, "password": "testpass"}),
        None,
    )
    .await;
    assert_eq!(status, 200, "Login: {:?}", body);
    assert!(body["token"].is_string());
}

#[tokio::test]
async fn t03_register_duplicate_email() {
    let (_, email) = create_user("dup").await;

    let (status, body) = post(
        "/auth/register",
        json!({
            "username": "other_name",
            "email": &email,
            "password": "testpass"
        }),
        None,
    )
    .await;
    assert_eq!(status, 409, "Should conflict: {:?}", body);
}

#[tokio::test]
async fn t04_login_wrong_password() {
    let (_, email) = create_user("wrongpw").await;

    let (status, _) = post(
        "/auth/login",
        json!({"email": &email, "password": "WRONG"}),
        None,
    )
    .await;
    assert_eq!(status, 401);
}

#[tokio::test]
async fn t05_me_without_token() {
    let (status, _) = get("/me", None).await;
    assert_eq!(status, 401);
}

#[tokio::test]
async fn t06_me_with_token() {
    let (token, _) = create_user("me").await;
    let (status, body) = get("/me", Some(&token)).await;
    assert_eq!(status, 200);
    assert!(body["id"].is_string());
    assert!(body["username"].is_string());
}

// ============================================================
//  TESTS — SERVERS
// ============================================================

#[tokio::test]
async fn t07_create_server() {
    let (token, _) = create_user("srv").await;

    let (status, body) = post(
        "/servers",
        json!({"name": "Test Server", "description": "A test"}),
        Some(&token),
    )
    .await;
    assert_eq!(status, 201, "Create server: {:?}", body);
    assert_eq!(body["name"], "Test Server");
    assert!(body["invite_code"].is_string(), "Should have invite_code");
}

#[tokio::test]
async fn t08_create_server_auto_general_channel() {
    let (token, _) = create_user("gen").await;

    let (_, server) = post("/servers", json!({"name": "General Test"}), Some(&token)).await;
    let sid = server["id"].as_str().unwrap();

    let (status, channels) = get(&format!("/servers/{}/channels", sid), Some(&token)).await;
    assert_eq!(status, 200);
    let channels = channels.as_array().unwrap();
    assert_eq!(channels.len(), 1);
    assert_eq!(channels[0]["name"], "general");
}

#[tokio::test]
async fn t09_list_servers_only_mine() {
    let (token_a, _) = create_user("lista").await;
    let (token_b, _) = create_user("listb").await;

    post("/servers", json!({"name": "Server A"}), Some(&token_a)).await;
    post("/servers", json!({"name": "Server B"}), Some(&token_b)).await;

    let (_, servers) = get("/servers", Some(&token_a)).await;
    let names: Vec<&str> = servers
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Server A"));
    assert!(!names.contains(&"Server B"));
}

#[tokio::test]
async fn t10_update_server_owner_only() {
    let (owner_token, _) = create_user("updown").await;
    let (member_token, _) = create_user("upmem").await;

    let (_, server) = post("/servers", json!({"name": "UpdSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();
    let code = server["invite_code"].as_str().unwrap();

    post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;

    let (status, _) = put(
        &format!("/servers/{}", sid),
        json!({"name": "Hacked"}),
        &member_token,
    )
    .await;
    assert_eq!(status, 403);

    let (status, body) = put(
        &format!("/servers/{}", sid),
        json!({"name": "Updated"}),
        &owner_token,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["name"], "Updated");
}

#[tokio::test]
async fn t11_delete_server_owner_only() {
    let (owner_token, _) = create_user("delown").await;
    let (member_token, _) = create_user("delmem").await;

    let (_, server) = post("/servers", json!({"name": "DelSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();
    let code = server["invite_code"].as_str().unwrap();

    post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;

    let status = delete(&format!("/servers/{}", sid), &member_token).await;
    assert_eq!(status, 403);

    let status = delete(&format!("/servers/{}", sid), &owner_token).await;
    assert_eq!(status, 204);
}

// ============================================================
//  TESTS — MEMBERS
// ============================================================

#[tokio::test]
async fn t12_join_with_invite_code() {
    let (owner_token, _) = create_user("joinown").await;
    let (member_token, _) = create_user("joinmem").await;

    let (_, server) = post("/servers", json!({"name": "JoinSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();
    let code = server["invite_code"].as_str().unwrap();

    let (status, body) = post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;
    assert_eq!(status, 201, "Join: {:?}", body);
    assert_eq!(body["role"], "member");
}

#[tokio::test]
async fn t13_join_with_wrong_code() {
    let (owner_token, _) = create_user("badjoin").await;
    let (member_token, _) = create_user("badjoinm").await;

    let (_, server) = post("/servers", json!({"name": "BadCode"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();

    let (status, _) = post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": "WRONG123"}),
        Some(&member_token),
    )
    .await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn t14_join_already_member() {
    let (owner_token, _) = create_user("alrjoin").await;
    let (member_token, _) = create_user("alrjoinm").await;

    let (_, server) = post("/servers", json!({"name": "AlrSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();
    let code = server["invite_code"].as_str().unwrap();

    post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;

    let (status, _) = post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;
    assert_eq!(status, 409);
}

#[tokio::test]
async fn t15_owner_cannot_leave() {
    let (owner_token, _) = create_user("noleave").await;

    let (_, server) = post(
        "/servers",
        json!({"name": "NoLeaveSrv"}),
        Some(&owner_token),
    )
    .await;
    let sid = server["id"].as_str().unwrap();

    let status = delete(&format!("/servers/{}/leave", sid), &owner_token).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn t16_member_can_leave() {
    let (owner_token, _) = create_user("canleave").await;
    let (member_token, _) = create_user("canleavem").await;

    let (_, server) = post("/servers", json!({"name": "LeaveSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();
    let code = server["invite_code"].as_str().unwrap();

    post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;

    let status = delete(&format!("/servers/{}/leave", sid), &member_token).await;
    assert_eq!(status, 204);
}

#[tokio::test]
async fn t17_list_members() {
    let (owner_token, _) = create_user("memlist").await;
    let (member_token, _) = create_user("memlistm").await;

    let (_, server) = post(
        "/servers",
        json!({"name": "MemListSrv"}),
        Some(&owner_token),
    )
    .await;
    let sid = server["id"].as_str().unwrap();
    let code = server["invite_code"].as_str().unwrap();

    post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;

    let (status, members) = get(&format!("/servers/{}/members", sid), Some(&owner_token)).await;
    assert_eq!(status, 200);
    let members = members.as_array().unwrap();
    assert_eq!(members.len(), 2);

    let roles: Vec<&str> = members
        .iter()
        .map(|m| m["role"].as_str().unwrap())
        .collect();
    assert!(roles.contains(&"owner"));
    assert!(roles.contains(&"member"));
}

#[tokio::test]
async fn t18_server_multiple() {
    let (owner_token, _) = create_user("multi").await;
    let (member_token, _) = create_user("multim").await;

    let (_, s1) = post("/servers", json!({"name": "Multi1"}), Some(&owner_token)).await;
    let (_, s2) = post("/servers", json!({"name": "Multi2"}), Some(&owner_token)).await;

    let sid1 = s1["id"].as_str().unwrap();
    let sid2 = s2["id"].as_str().unwrap();
    let code1 = s1["invite_code"].as_str().unwrap();
    let code2 = s2["invite_code"].as_str().unwrap();

    let (st1, _) = post(
        &format!("/servers/{}/join", sid1),
        json!({"invite_code": code1}),
        Some(&member_token),
    )
    .await;
    let (st2, _) = post(
        &format!("/servers/{}/join", sid2),
        json!({"invite_code": code2}),
        Some(&member_token),
    )
    .await;
    assert_eq!(st1, 201);
    assert_eq!(st2, 201);

    let (_, servers) = get("/servers", Some(&member_token)).await;
    let names: Vec<&str> = servers
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Multi1"));
    assert!(names.contains(&"Multi2"));
}

// ============================================================
//  TESTS — CHANNELS
// ============================================================

#[tokio::test]
async fn t19_channel_crud_admin_only() {
    let (owner_token, _) = create_user("chown").await;
    let (member_token, _) = create_user("chmem").await;

    let (_, server) = post("/servers", json!({"name": "ChSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();
    let code = server["invite_code"].as_str().unwrap();

    post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;

    let (status, _) = post(
        &format!("/servers/{}/channels", sid),
        json!({"name": "secret"}),
        Some(&member_token),
    )
    .await;
    assert_eq!(status, 403);

    let (status, ch) = post(
        &format!("/servers/{}/channels", sid),
        json!({"name": "dev"}),
        Some(&owner_token),
    )
    .await;
    assert_eq!(status, 201);
    let cid = ch["id"].as_str().unwrap();

    let status = delete(&format!("/channels/{}", cid), &member_token).await;
    assert_eq!(status, 403);

    let status = delete(&format!("/channels/{}", cid), &owner_token).await;
    assert_eq!(status, 204);
}

// ============================================================
//  TESTS — INVITATIONS
// ============================================================

#[tokio::test]
async fn t20_create_invitation_admin_only() {
    let (owner_token, _) = create_user("invown").await;
    let (member_token, _) = create_user("invmem").await;

    let (_, server) = post("/servers", json!({"name": "InvSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();
    let code = server["invite_code"].as_str().unwrap();

    post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": code}),
        Some(&member_token),
    )
    .await;

    let (status, _) = post(
        &format!("/servers/{}/invitations", sid),
        json!({"max_uses": 5}),
        Some(&member_token),
    )
    .await;
    assert_eq!(status, 403);

    let (status, inv) = post(
        &format!("/servers/{}/invitations", sid),
        json!({"max_uses": 5, "expires_in_hours": 1}),
        Some(&owner_token),
    )
    .await;
    assert_eq!(status, 201);
    assert!(inv["code"].is_string());
    assert_eq!(inv["max_uses"], 5);
}

#[tokio::test]
async fn t21_join_with_custom_invitation() {
    let (owner_token, _) = create_user("custinv").await;
    let (member_token, _) = create_user("custinvm").await;

    let (_, server) = post(
        "/servers",
        json!({"name": "CustInvSrv"}),
        Some(&owner_token),
    )
    .await;
    let sid = server["id"].as_str().unwrap();

    let (_, inv) = post(
        &format!("/servers/{}/invitations", sid),
        json!({"max_uses": 1}),
        Some(&owner_token),
    )
    .await;
    let inv_code = inv["code"].as_str().unwrap();

    let (status, body) = post(
        &format!("/servers/{}/join", sid),
        json!({"invite_code": inv_code}),
        Some(&member_token),
    )
    .await;
    assert_eq!(status, 201, "Join custom: {:?}", body);
    assert_eq!(body["role"], "member");
}

// ============================================================
//  TESTS — ERROR CASES
// ============================================================

#[tokio::test]
async fn t22_access_without_auth() {
    let (status, _) = get("/servers", None).await;
    assert_eq!(status, 401);

    let (status, _) = post("/servers", json!({"name": "x"}), None).await;
    assert_eq!(status, 401);
}

#[tokio::test]
async fn t23_non_member_cannot_see_channels() {
    let (owner_token, _) = create_user("novis").await;
    let (other_token, _) = create_user("noviso").await;

    let (_, server) = post("/servers", json!({"name": "NoVisSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();

    let (status, _) = get(&format!("/servers/{}/channels", sid), Some(&other_token)).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn t24_non_member_cannot_see_server() {
    let (owner_token, _) = create_user("nosee").await;
    let (other_token, _) = create_user("noseeo").await;

    let (_, server) = post("/servers", json!({"name": "NoSeeSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();

    let (status, _) = get(&format!("/servers/{}", sid), Some(&other_token)).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn t25_non_member_cannot_see_members() {
    let (owner_token, _) = create_user("nomem").await;
    let (other_token, _) = create_user("nomemo").await;

    let (_, server) = post("/servers", json!({"name": "NoMemSrv"}), Some(&owner_token)).await;
    let sid = server["id"].as_str().unwrap();

    let (status, _) = get(&format!("/servers/{}/members", sid), Some(&other_token)).await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn t26_invalid_token() {
    let (status, _) = get("/me", Some("invalid.jwt.token")).await;
    assert_eq!(status, 401);
}
