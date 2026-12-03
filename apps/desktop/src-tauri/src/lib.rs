use vault_core::ServerHealthResponse;

#[tauri::command]
async fn check_company_server(server_url: String) -> Result<ServerHealthResponse, String> {
    let base = server_url.trim().trim_end_matches('/');
    if !base.starts_with("http://") && !base.starts_with("https://") {
        return Err("La URL debe comenzar con http:// o https://".to_string());
    }

    let url = format!("{}/api/health", base);
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Error de red al conectar con {}: {}", url, e))?;

    if !response.status().is_success() {
        return Err(format!("El servidor respondió con estado {}", response.status()));
    }

    response
        .json::<ServerHealthResponse>()
        .await
        .map_err(|e| format!("Respuesta inválida del servidor: {}", e))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![check_company_server])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
