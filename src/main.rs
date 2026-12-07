use axum::{
    extract::{Form, State},
    response::{Html, Redirect},
    routing::get,
    Router,
};
use serde::Deserialize;
use sqlx::{sqlite::SqlitePoolOptions, FromRow, SqlitePool};

// Structure représentant une ligne de la base de données
#[derive(FromRow)]
struct Message {
    auteur: String,
    contenu: String,
}

// Structure pour récupérer les données envoyées par le formulaire HTML
#[derive(Deserialize)]
struct NouveauMessage {
    auteur: String,
    contenu: String,
}

#[tokio::main]
async fn main() {
    // 1. Création/connexion au fichier SQLite local "donnees.db"
    let pool = SqlitePoolOptions::new()
        .connect("sqlite:donnees.db?mode=rwc")
        .await
        .expect("Impossible de créer ou d'ouvrir la base SQLite");
        

    // 2. Création automatique de la table si elle n'existe pas encore
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            auteur TEXT NOT NULL,
            contenu TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .unwrap();

    // 3. Définition des routes (GET affiche la page, POST reçoit le formulaire)
    let app = Router::new()
        .route("/", get(afficher_page).post(ajouter_message))
        .with_state(pool);

    //let adresse = "127.0.0.1:3000";
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let adresse = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&adresse).await.unwrap();
    println!("🚀 Site avec base SQLite lancé sur : http://{}", adresse);

    axum::serve(listener, app).await.unwrap();
}

// Affiche le formulaire et la liste des messages enregistrés
async fn afficher_page(State(pool): State<SqlitePool>) -> Html<String> {
    // Lecture des messages depuis SQLite (du plus récent au plus ancien)
    let messages = sqlx::query_as::<_, Message>(
        "SELECT auteur, contenu FROM messages ORDER BY id DESC",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    // Construction du HTML pour chaque message
    let mut liste_html = String::new();
    for msg in messages {
        liste_html.push_str(&format!(
            "<div class='msg'><strong>{}</strong> : {}</div>",
            msg.auteur, msg.contenu
        ));
    }

    Html(format!(
        r#"<!DOCTYPE html>
        <html lang="fr">
        <head>
            <meta charset="UTF-8">
            <title>Livre d'or Rust + SQLite</title>
            <style>
                body {{ font-family: system-ui, sans-serif; max-width: 600px; margin: 40px auto; padding: 20px; line-height: 1.5; }}
                form {{ display: flex; flex-direction: column; gap: 10px; background: #f4f4f4; padding: 15px; border-radius: 8px; }}
                input, textarea, button {{ padding: 8px; font-size: 1rem; }}
                button {{ background: #d34516; color: white; border: none; border-radius: 4px; cursor: pointer; font-weight: bold; }}
                .msg {{ border-bottom: 1px solid #ddd; padding: 10px 0; }}
            </style>
        </head>
        <body>
            <h1>🦀 Livre d'or (Rust + SQLite)</h1>
            <form method="post" action="/">
                <input type="text" name="auteur" placeholder="Votre nom" required>
                <textarea name="contenu" placeholder="Votre message..." rows="3" required></textarea>
                <button type="submit">Enregistrer dans SQLite</button>
            </form>
            <h2>Messages enregistrés :</h2>
            {}
        </body>
        </html>"#,
        liste_html
    ))
}

// Reçoit le formulaire, insère en base et recharge la page
async fn ajouter_message(
    State(pool): State<SqlitePool>,
    Form(form): Form<NouveauMessage>,
) -> Redirect {
    // Requête préparée ($1, $2) : protège automatiquement contre les injections SQL
    sqlx::query("INSERT INTO messages (auteur, contenu) VALUES ($1, $2)")
        .bind(&form.auteur)
        .bind(&form.contenu)
        .execute(&pool)
        .await
        .unwrap();

    Redirect::to("/")
}
