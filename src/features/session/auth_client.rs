use std::error;
use std::time::{Duration, Instant};

use reqwest::Client;
use serde::Deserialize;
use tiny_http::{Method, Response, Server, StatusCode};
use url::Url;

use crate::features::config::BaroukConfig;
use super::pkce::PkceChallenge;

type AuthError = Box<dyn error::Error + Send + Sync>;

const AUTH_TIMEOUT: Duration = Duration::from_secs(300);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const CALLBACK_PATH: &str = "/callback";

#[derive(Deserialize)]
struct TokenResponse {
    #[serde(rename = "accessToken")]
    access_token: String,
}

pub(super) struct AuthClient {
    server_address: String,
    callback_port: u16,
}

impl AuthClient {
    fn start_callback_server(&self) -> Result<Server, AuthError> {
        Server::http(("127.0.0.1", self.callback_port))
    }

    fn wait_for_code(server: &Server, expected_state: &str) -> Result<String, AuthError> {
        let deadline = Instant::now() + AUTH_TIMEOUT;
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or("Authentication timeout")?;
            let request = server
                .recv_timeout(remaining)?
                .ok_or("Authentication timeout")?;
            let callback_url = format!("http://127.0.0.1{}", request.url());
            let callback_url = Url::parse(&callback_url)?;

            if request.method() != &Method::Get || callback_url.path() != CALLBACK_PATH {
                let response = Response::empty(StatusCode(404));
                request.respond(response)?;
                continue;
            }

            let state = Self::query_param(&callback_url, "state");
            let code = Self::query_param(&callback_url, "code");

            if state.as_deref() == Some(expected_state) && let Some(code) = code {
                let response = Response::from_string("Authentication received");
                request.respond(response)?;
                return Ok(code);
            }

            let response = Response::from_string("Invalid callback").with_status_code(400);
            request.respond(response)?;
        }
    }

    async fn exchange_code(&self, code: &str, verifier: &str) -> Result<String, AuthError> {
        let endpoint = format!("{}/auth/cli/token", self.server_address);
        let endpoint = Url::parse(&endpoint)?;
        let client = Client::builder().timeout(REQUEST_TIMEOUT).build()?;
        let request = client.post(endpoint).form(&[
            ("code", code),
            ("code_verifier", verifier)
        ]);
        let response = request.send().await?
            .error_for_status()?
            .json::<TokenResponse>().await?;
        Ok(response.access_token)
    }

    fn login_url(&self, port: u16, pkce: &PkceChallenge) -> Result<Url, AuthError> {
        let url = format!("{}/auth/cli/start", self.server_address);
        let mut url = Url::parse(&url)?;
        url.query_pairs_mut()
            .append_pair("code_challenge", &pkce.challenge)
            .append_pair("port", &port.to_string())
            .append_pair("state", &pkce.state);
        Ok(url)
    }

    fn query_param(url: &Url, name: &str) -> Option<String> {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    }
}

impl AuthClient {
    pub async fn login(&self) -> Result<String, AuthError> {
        let pkce = PkceChallenge::new();
        let server = self.start_callback_server()?;
        let port = server.server_addr().to_ip().ok_or("Invalid callback server address")?.port();
        let login_url = self.login_url(port, &pkce)?;

        open::that(login_url.as_str())?;

        let state = pkce.state;
        let code = tokio::task::spawn_blocking(move || Self::wait_for_code(&server, &state)).await??;
        self.exchange_code(&code, &pkce.verifier).await
    }

    pub fn logout(&self) -> Result<(), Box<dyn error::Error>> {
        let logout_url = format!("{}/logout", self.server_address);
        open::that(logout_url)?;
        Ok(())
    }
}

impl From<&BaroukConfig> for AuthClient {
    fn from(value: &BaroukConfig) -> Self {
        Self {
            server_address: value.server.address
                .trim_end_matches('/')
                .to_owned(),
            callback_port: value.server.callback_port,
        }
    }
}
