use guphub_control_plane::api::ApiDoc;
use std::{env, fs};
use utoipa::OpenApi;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json = format!("{}\n", ApiDoc::openapi().to_pretty_json()?);
    if let Some(path) = env::args().nth(1) {
        fs::write(path, json)?;
    } else {
        println!("{json}");
    }
    Ok(())
}
