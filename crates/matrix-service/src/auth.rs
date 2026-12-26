use crate::{client::builder, config};
use directories::ProjectDirs;
use keyring::Entry;
use matrix_sdk::{
    Client,
    authentication::matrix::MatrixSession,
    ruma::{UserId, api::error::ErrorKind},
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;

pub type Outcome<T> = Result<T, &'static str>;
const VAULT: &str = "Unlock your OS credential store and try again.";
const STORE: &str = "Could not open the local Matrix store.";
const LOGIN: &str = "Login failed. Check the account, server and connection.";

#[derive(Clone, Debug)]
pub struct LoginOptions {
    pub url: String,
    pub password: bool,
    pub sso: bool,
}

pub async fn discover(input: String) -> Outcome<LoginOptions> {
    let server = crate::client::connect(&input)
        .await
        .map_err(|_| "Could not connect. Enter a server name or its full HTTPS base URL.")?;
    let client = builder()
        .map_err(|_| LOGIN)?
        .homeserver_url(&server.url)
        .build()
        .await
        .map_err(|_| LOGIN)?;
    flows(&client).await
}

async fn flows(client: &Client) -> Outcome<LoginOptions> {
    let types = client
        .matrix_auth()
        .get_login_types()
        .await
        .map_err(|_| "Could not load login methods.")?;
    let has = |name: &str| types.flows.iter().any(|f| f.login_type() == name);
    Ok(LoginOptions {
        url: client.homeserver().to_string(),
        password: has("m.login.password"),
        sso: has("m.login.sso"),
    })
}

#[derive(Serialize, Deserialize)]
struct Saved {
    url: String,
    folder: Uuid,
    passphrase: String,
    session: MatrixSession,
}

async fn vault<T: Send + 'static>(
    f: impl FnOnce(Entry) -> Outcome<T> + Send + 'static,
) -> Outcome<T> {
    tokio::task::spawn_blocking(move || {
        f(Entry::new("org.russy.desktop", "session-v1").map_err(|_| VAULT)?)
    })
    .await
    .map_err(|_| VAULT)?
}

async fn read() -> Outcome<Option<Saved>> {
    vault(|entry| match entry.get_password() {
        Ok(data) => serde_json::from_str(&data)
            .map(Some)
            .map_err(|_| "Saved session is unreadable."),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err(VAULT),
    })
    .await
}

pub async fn forget() -> Outcome<()> {
    vault(|entry| match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(VAULT),
    })
    .await
}

async fn open(url: &str, folder: Uuid, key: &str) -> Outcome<Client> {
    config::explicit(url).map_err(|_| "Invalid session URL.")?;
    let path = ProjectDirs::from("org", "Russy", "Russy")
        .ok_or(STORE)?
        .data_local_dir()
        .join(folder.to_string());
    tokio::fs::create_dir_all(&path).await.map_err(|_| STORE)?;
    builder()
        .map_err(|_| STORE)?
        .homeserver_url(url)
        .respect_login_well_known(false)
        .with_encryption_settings(crate::crypto::settings())
        .sqlite_store(path, Some(key))
        .build()
        .await
        .map_err(|_| STORE)
}

pub async fn restore() -> Outcome<Option<Client>> {
    let Some(data) = read().await? else {
        return Ok(None);
    };
    let client = open(&data.url, data.folder, &data.passphrase).await?;
    client.send_queue().set_enabled(false).await;
    client
        .restore_session(data.session)
        .await
        .map_err(|_| "Session restore failed. Retry or forget this device locally.")?;
    Ok(Some(client))
}

pub enum Method {
    Password(String, String),
    Browser,
}

async fn authenticate(client: &Client, method: Method) -> Outcome<()> {
    let auth = client.matrix_auth();
    let result = match method {
        Method::Password(user, password) => {
            let user = user.trim();
            if user.is_empty()
                || password.is_empty()
                || (user.starts_with('@') && UserId::parse(user).is_err())
            {
                return Err("Enter a username or full Matrix ID and password.");
            }
            auth.login_username(user, &password)
                .initial_device_display_name("Russy Desktop")
                .await
        }
        Method::Browser => tokio::time::timeout(
            Duration::from_secs(180),
            auth.login_sso(|url| async move {
                webbrowser::open(&url)?;
                Ok(())
            })
            .initial_device_display_name("Russy Desktop")
            .send(),
        )
        .await
        .map_err(|_| "Browser login timed out.")?,
    };
    result
        .map(|_| ())
        .map_err(|e| match e.client_api_error_kind() {
            Some(ErrorKind::Forbidden) => "Login denied. Check your username and password.",
            Some(ErrorKind::LimitExceeded(_)) => "Too many requests. Wait before retrying.",
            _ => LOGIN,
        })
}

pub async fn login(options: LoginOptions, method: Method) -> Outcome<Client> {
    if !match method {
        Method::Password(..) => options.password,
        Method::Browser => options.sso,
    } {
        return Err("Unsupported login method.");
    }
    if read().await?.is_some() {
        return Err("A session already exists. Restart to restore it.");
    }
    let folder = Uuid::new_v4();
    let passphrase = format!("{}{}", Uuid::new_v4(), Uuid::new_v4());
    let client = open(&options.url, folder, &passphrase).await?;
    authenticate(&client, method).await?;
    let saved = Saved {
        url: options.url,
        folder,
        passphrase,
        session: client.matrix_auth().session().ok_or(LOGIN)?,
    };
    if vault(move |entry| {
        entry
            .set_password(&serde_json::to_string(&saved).map_err(|_| VAULT)?)
            .map_err(|_| VAULT)
    })
    .await
    .is_err()
    {
        let _ = client.matrix_auth().logout().await;
        return Err(
            "Could not save the session. Check your credential store and review active devices.",
        );
    }
    Ok(client)
}

/// False means the local credential was cleared but revocation was not confirmed.
pub async fn logout(client: Client) -> Outcome<bool> {
    client.send_queue().set_enabled(false).await;
    forget().await?;
    Ok(matches!(
        tokio::time::timeout(Duration::from_secs(15), client.matrix_auth().logout()).await,
        Ok(Ok(_))
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path_regex},
    };
    #[tokio::test]
    async fn methods_and_denied_login() {
        let server = MockServer::start().await;
        Mock::given(path_regex(".*/versions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"versions":["v1.11"]})))
            .mount(&server)
            .await;
        Mock::given(path_regex(".*/login"))
            .and(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!({"flows":[{"type":"m.login.password"},{"type":"m.login.sso"}]}),
            ))
            .mount(&server)
            .await;
        Mock::given(path_regex(".*/login"))
            .and(method("POST"))
            .respond_with(
                ResponseTemplate::new(403).set_body_json(
                    json!({"errcode":"M_FORBIDDEN","error":"private server detail"}),
                ),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client = Client::builder()
            .homeserver_url(server.uri())
            .build()
            .await
            .unwrap();
        let methods = flows(&client).await.unwrap();
        assert!(methods.password && methods.sso);
        for (name, reason) in [("@bad", "Enter"), ("@test:example.org", "Login denied")] {
            let error = authenticate(
                &client,
                Method::Password(name.into(), Uuid::new_v4().to_string()),
            )
            .await
            .unwrap_err();
            assert!(error.starts_with(reason));
        }
        assert!(client.matrix_auth().session().is_none());
    }
}
