use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use guphub_control_plane::config::{Config, Environment};
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

const ALICE: &str = "11111111-1111-4111-8111-111111111111";
const BOB: &str = "22222222-2222-4222-8222-222222222222";
const PUBLIC_CALL: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const PRIVATE_CALL: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    if config.environment != Environment::Local {
        return Err("seed refuses to run outside GUPHUB_ENV=local".into());
    }
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(config.database_url())
        .await?;
    let alice = Uuid::parse_str(ALICE)?;
    let bob = Uuid::parse_str(BOB)?;
    let public = Uuid::parse_str(PUBLIC_CALL)?;
    let private = Uuid::parse_str(PRIVATE_CALL)?;
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO users(id,handle,display_name,bio) VALUES($1,'host_alice','Host Alice','Deterministic local host'),($2,'listener_bob','Listener Bob','Deterministic local listener') ON CONFLICT(id) DO UPDATE SET display_name=excluded.display_name") .bind(alice).bind(bob).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO calls(id,host_user_id,title,description,state,access,scheduled_for,livekit_room_name) VALUES($1,$2,'Coffee and product craft','Public local demo call','scheduled','public',now()+interval '1 hour',$3),($4,$2,'Private founder roundtable','Private local demo call','scheduled','private',now()+interval '2 hours',$5) ON CONFLICT(id) DO UPDATE SET title=excluded.title") .bind(public).bind(alice).bind(format!("call-{public}")).bind(private).bind(format!("call-{private}")).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO call_memberships(call_id,user_id,role) VALUES($1,$3,'host'),($2,$3,'host') ON CONFLICT DO NOTHING").bind(public).bind(private).bind(alice).execute(&mut *tx).await?;
    let salt = SaltString::encode_b64(private.as_bytes()).expect("UUID is a valid salt");
    let hash = Argon2::default()
        .hash_password(b"guphub-local", &salt)
        .expect("static local seed input hashes")
        .to_string();
    sqlx::query("INSERT INTO call_access_credentials(call_id,code_hash,algorithm) VALUES($1,$2,'argon2id') ON CONFLICT(call_id) DO UPDATE SET code_hash=excluded.code_hash,algorithm=excluded.algorithm,rotated_at=now()").bind(private).bind(hash).execute(&mut *tx).await?;
    tx.commit().await?;
    println!("seeded Host Alice {alice}, Listener Bob {bob}; private access code: guphub-local");
    Ok(())
}
