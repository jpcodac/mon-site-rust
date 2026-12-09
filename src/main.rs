use axum::{
    extract::{Form, State},
    response::{Html, Redirect},
    routing::get,
    Router,
};
use libsql::{Builder, Database};
use serde::Deserialize;
use std::{env, sync::Arc};

#[derive(Deserialize)]
struct NouveauMessage {
    auteur: String,
    contenu: String,
}

#[tokio::main]
async fn main() {
    // 1. Connexion à Turso (cloud) ou fallback en local
    let url = env::var("TURSO_DATABASE_URL").expect("TURSO_DATABASE_URL manquant");
    let token = env::var("TURSO_AUTH_TOKEN").expect("TURSO_AUTH_TOKEN manquant");

    let db = Builder::new_remote(url, token)
        .build()
        .await
        .expect("Impossible de se connecter à Turso");

    let conn = db.connect().unwrap();

    // 2. Création de la table dans Turso si elle n'existe pas
    conn.execute(
        "CREATE TABLE IF NOT EXISTS messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            auteur TEXT NOT NULL,
            contenu TEXT NOT NULL
        )",
        (),
    )
    .await
    .unwrap();

    let app = Router::new()
        .route("/", get(afficher_page).post(ajouter_message))
        .with_state(Arc::new(db));

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let adresse = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&adresse).await.unwrap();

    println!("🚀 Site connecté à Turso lancé sur : http://{}", adresse);
    axum::serve(listener, app).await.unwrap();
}

async fn afficher_page(State(db): State<Arc<Database>>) -> Html<String> {
    let conn = db.connect().unwrap();
    let mut rows = conn
        .query("SELECT auteur, contenu FROM messages ORDER BY id DESC", ())
        .await
        .unwrap();

    let mut liste_html = String::new();
    while let Some(row) = rows.next().await.unwrap() {
        let auteur: String = row.get(0).unwrap();
        let contenu: String = row.get(1).unwrap();
        liste_html.push_str(&format!(
            "<div class='msg'><strong>{}</strong> : {}</div>",
            auteur, contenu
        ));
    }

    Html(format!(
        r#"<!DOCTYPE html>
        <html lang="fr">
        <head>
            <meta charset="UTF-8">
            <title>Livre d'or Rust + Turso</title>
            <style>
                body {{ font-family: system-ui, sans-serif; max-width: 600px; margin: 40px auto; padding: 20px; }}
                form {{ display: flex; flex-direction: column; gap: 10px; background: #f4f4f4; padding: 15px; border-radius: 8px; }}
                input, textarea, button {{ padding: 8px; font-size: 1rem; }}
                button {{ background: #d34516; color: white; border: none; border-radius: 4px; cursor: pointer; font-weight: bold; }}
                .msg {{ border-bottom: 1px solid #ddd; padding: 10px 0; }}
            </style>
        </head>
        <body>
            <h1>🦀 Livre d'or permanent (Rust + Turso)</h1>
            <form method="post" action="/">
                <input type="text" name="auteur" placeholder="Votre nom" required>
                <textarea name="contenu" placeholder="Votre message..." rows="3" required></textarea>
                <button type="submit">Enregistrer dans le cloud Turso</button>
            </form>
            <h2>Messages enregistrés :</h2>
            {}
        </body>
        </html>"#,
        liste_html
    ))
}

async fn ajouter_message(
    State(db): State<Arc<Database>>,
    Form(form): Form<NouveauMessage>,
) -> Redirect {
    let conn = db.connect().unwrap();
    conn.execute(
        "INSERT INTO messages (auteur, contenu) VALUES (?1, ?2)",
        [form.auteur, form.contenu],
    )
    .await
    .unwrap();

    Redirect::to("/")
}
