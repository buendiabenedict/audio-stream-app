use serde::Serialize;

#[derive(Serialize)]
pub struct ConnectionInfo {
    pub ip: String,
    pub port: u16,
    pub token: String,
}

pub fn generate_qr_data(ip: &str, port: u16, token: &str) -> String {
    serde_json::to_string(&ConnectionInfo {
        ip: ip.to_string(),
        port,
        token: token.to_string(),
    })
    .unwrap_or_default()
}
