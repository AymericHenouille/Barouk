use std::time::{Duration, Instant};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use reqwest::Client;
use sha2::{Digest, Sha256};
use url::Url;
use tiny_http::{Server, Method, Response, StatusCode};
use serde::Deserialize;

use crate::features::config::barouk_config::BaroukConfig;

fn generate_random_secret() -> String {
    let bytes: [u8; 32] = rand::random();
    URL_SAFE_NO_PAD.encode(bytes)
}

fn generate_code_challenge(verifier: &str) -> String {
    let bytes = verifier.as_bytes();
    let hash = Sha256::digest(bytes);
    URL_SAFE_NO_PAD.encode(hash)
}

fn extract_value(url: &Url, target_key: &str) -> Option<String> {
    url.query_pairs()
        .find(|(key, _)| key == target_key)
        .map(|(_, value)| value.into_owned())
}

#[derive(Deserialize)]
struct TokenResponse {
    #[serde(rename = "accessToken")]
    access_token: String,
}

pub struct BaroukLogin {
    pub code_verifier: String,
    pub code_challenge: String,
    pub state: String,
    pub server_address: String,
    pub login_port: u32,
}

impl BaroukLogin {
    pub fn from_config(config: &BaroukConfig) -> Self {
        let code_verifier = generate_random_secret();
        let code_challenge = generate_code_challenge(&code_verifier);
        let state = generate_random_secret();
        let server_address = config.server.address.to_owned();
        let login_port = config.server.login_port;
        Self {
            code_verifier, 
            code_challenge, 
            state,
            server_address,
            login_port,
        }
    }

    pub fn server_url(&self) -> String {
        let port = self.login_port;
        format!("127.0.0.1:{}", port)
    }

    pub fn login_url(&self, server: &Server) -> Result<String, Box<dyn std::error::Error>> {
        let port = server.server_addr().to_ip().ok_or("Invalid server address")?.port();
        let login_path = format!("{}/auth/cli/start", self.server_address.to_string().trim_end_matches('/')); 
        let mut login_url = Url::parse(&login_path)?;

        login_url.query_pairs_mut()
            .append_pair("code_challenge", &self.code_challenge)
            .append_pair("port", port.to_string().as_str())
            .append_pair("state", &self.state);

        Ok(login_url.as_str().to_string())
    }

    pub fn logout_url(&self) -> String {
        format!("{}/logout", self.server_address)
    }

    pub fn wait_for_code(&self, server: &Server) -> Result<String, Box<dyn std::error::Error>> {
        let timeout_msg = "Authentication timeout";
        let deadline = Instant::now() + Duration::from_secs(300);
        let code = loop {
            let remaining = deadline.checked_duration_since(Instant::now()).ok_or(timeout_msg)?;
            let request = server.recv_timeout(remaining)?.ok_or(timeout_msg)?;
            let callback = format!("{}{}", self.server_address, request.url());
            let callback_url = Url::parse(&callback)?;

            if request.method() != &Method::Get || callback_url.path() != "/callback" {
                request.respond(Response::empty(StatusCode(404)))?;
                continue;
            }

            let code = extract_value(&callback_url, "code");
            let state = extract_value(&callback_url, "state");

            if code.is_none() || state.as_deref() != Some(&self.state) {
                request.respond(
                    Response::from_string("Invalid callback")
                        .with_status_code(400)
                )?;
                continue;
            }

            request.respond(Response::from_string("Authentication received. You can close this window."))?;
            break code.unwrap();
        };
        Ok(code)
    }

    pub async fn exchange_code(&self, code: &str) -> Result<String, Box<dyn std::error::Error>> {
        let endpoint = format!("{}/auth/cli/token", self.server_address);
        let response = Client::builder()
            .timeout(Duration::from_secs(15))
            .build()?
            .post(endpoint)
            .form(&[
                ("code", code),
                ("code_verifier", &self.code_verifier)
            ])
            .send()
            .await?
            .error_for_status()?;
        let token_response = response.json::<TokenResponse>().await?;
        Ok(token_response.access_token)
    }
}
