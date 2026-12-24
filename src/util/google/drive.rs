use crate::config::setting::Setting;
use eyre::{Result, eyre};
use reqwest::{Body, Client, Response, StatusCode, header};
use serde::Deserialize;
use serde_json::json;

const AUTHORIZE_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const SCOPE: &str = "https://www.googleapis.com/auth/drive";
const FOLDER_MIME: &str = "application/vnd.google-apps.folder";
const FILE_FIELDS: &str = "id,name,mimeType,size,trashed";

/// Where the Google APIs live; tests point these at a local server.
#[derive(Debug, Clone)]
pub struct DriveEndpoints {
    pub token: String,
    pub revoke: String,
    pub api: String,
    pub upload: String,
}

impl Default for DriveEndpoints {
    fn default() -> Self {
        Self {
            token: "https://oauth2.googleapis.com/token".to_string(),
            revoke: "https://oauth2.googleapis.com/revoke".to_string(),
            api: "https://www.googleapis.com/drive/v3".to_string(),
            upload: "https://www.googleapis.com/upload/drive/v3".to_string(),
        }
    }
}

impl DriveEndpoints {
    /// Google's hosts, or the ones under `GOOGLE_API_URL` when it is set.
    pub fn from_setting(setting: &Setting) -> Self {
        match &setting.google_api_url {
            Some(base) => Self {
                token: format!("{base}/token"),
                revoke: format!("{base}/revoke"),
                api: format!("{base}/drive/v3"),
                upload: format!("{base}/upload/drive/v3"),
            },
            None => Self::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveFile {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    pub size: Option<String>,
    #[serde(default)]
    pub trashed: bool,
}

impl DriveFile {
    pub fn is_folder(&self) -> bool {
        self.mime_type == FOLDER_MIME
    }

    /// Google Docs, Sheets and the like have no file content to copy.
    pub fn is_native(&self) -> bool {
        !self.is_folder() && self.mime_type.starts_with("application/vnd.google-apps.")
    }

    pub fn size_bytes(&self) -> i64 {
        self.size
            .as_deref()
            .and_then(|size| size.parse().ok())
            .unwrap_or(0)
    }
}

pub struct Tokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
}

/// Raised when Google no longer accepts the stored refresh token.
#[derive(Debug)]
pub struct AccessRevoked;

impl std::fmt::Display for AccessRevoked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Google Drive access was revoked")
    }
}

impl std::error::Error for AccessRevoked {}

pub fn authorize_url(client_id: &str, redirect_uri: &str, state: &str) -> String {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", SCOPE)
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent")
        .append_pair("state", state)
        .finish();
    format!("{AUTHORIZE_URL}?{query}")
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
}

pub async fn exchange_code(
    endpoints: &DriveEndpoints,
    client_id: &str,
    client_secret: &str,
    redirect_uri: &str,
    code: &str,
) -> Result<Tokens> {
    let token: TokenResponse = Client::new()
        .post(&endpoints.token)
        .form(&[
            ("code", code),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("redirect_uri", redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await?
        .error_for_status()
        .map_err(|e| eyre!("Google token exchange failed: {e}"))?
        .json()
        .await?;
    Ok(Tokens {
        access_token: token.access_token,
        refresh_token: token.refresh_token,
    })
}

/// Fails with [`AccessRevoked`] when the user withdrew access.
pub async fn refresh_access_token(
    endpoints: &DriveEndpoints,
    client_id: &str,
    client_secret: &str,
    refresh_token: &str,
) -> Result<String> {
    let response = Client::new()
        .post(&endpoints.token)
        .form(&[
            ("refresh_token", refresh_token),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await?;
    if matches!(
        response.status(),
        StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED
    ) {
        return Err(AccessRevoked.into());
    }
    let token: TokenResponse = response
        .error_for_status()
        .map_err(|e| eyre!("Google token refresh failed: {e}"))?
        .json()
        .await?;
    Ok(token.access_token)
}

pub async fn revoke(endpoints: &DriveEndpoints, token: &str) -> Result<()> {
    Client::new()
        .post(&endpoints.revoke)
        .form(&[("token", token)])
        .send()
        .await?;
    Ok(())
}

pub struct DriveClient {
    http: Client,
    endpoints: DriveEndpoints,
    token: String,
}

impl DriveClient {
    pub fn new(endpoints: DriveEndpoints, access_token: String) -> Self {
        Self {
            http: Client::new(),
            endpoints,
            token: access_token,
        }
    }

    pub async fn email(&self) -> Result<String> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct User {
            email_address: String,
        }
        #[derive(Deserialize)]
        struct About {
            user: User,
        }
        let about: About = self
            .get(&format!("{}/about", self.endpoints.api))
            .query(&[("fields", "user(emailAddress)")])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Ok(about.user.email_address)
    }

    /// The item, or `None` when it was deleted for good.
    pub async fn file(&self, id: &str) -> Result<Option<DriveFile>> {
        let response = self
            .get(&format!("{}/files/{id}", self.endpoints.api))
            .query(&[("fields", FILE_FIELDS)])
            .send()
            .await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        Ok(Some(response.error_for_status()?.json().await?))
    }

    /// The folders and files directly inside a folder, excluding trashed ones.
    pub async fn children(&self, parent_id: &str) -> Result<Vec<DriveFile>> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Page {
            files: Vec<DriveFile>,
            next_page_token: Option<String>,
        }
        let query = format!("'{parent_id}' in parents and trashed = false");
        let fields = format!("nextPageToken,files({FILE_FIELDS})");
        let mut files = Vec::new();
        let mut page_token = None;
        loop {
            let mut request = self.get(&format!("{}/files", self.endpoints.api)).query(&[
                ("q", query.as_str()),
                ("fields", fields.as_str()),
                ("pageSize", "1000"),
                ("orderBy", "folder,name"),
            ]);
            if let Some(token) = &page_token {
                request = request.query(&[("pageToken", token)]);
            }
            let page: Page = request.send().await?.error_for_status()?.json().await?;
            files.extend(page.files);
            match page.next_page_token {
                Some(token) => page_token = Some(token),
                None => return Ok(files),
            }
        }
    }

    pub async fn download(&self, id: &str) -> Result<Response> {
        Ok(self
            .get(&format!("{}/files/{id}", self.endpoints.api))
            .query(&[("alt", "media")])
            .send()
            .await?
            .error_for_status()?)
    }

    pub async fn create_folder(&self, name: &str, parent_id: &str) -> Result<DriveFile> {
        Ok(self
            .http
            .post(format!("{}/files", self.endpoints.api))
            .bearer_auth(&self.token)
            .query(&[("fields", FILE_FIELDS)])
            .json(&json!({ "name": name, "mimeType": FOLDER_MIME, "parents": [parent_id] }))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }

    /// Streams new content into a folder through a resumable upload session.
    pub async fn upload(
        &self,
        name: &str,
        parent_id: &str,
        content_type: &str,
        size: u64,
        body: Body,
    ) -> Result<DriveFile> {
        let session = self
            .http
            .post(format!("{}/files", self.endpoints.upload))
            .bearer_auth(&self.token)
            .query(&[("uploadType", "resumable"), ("fields", FILE_FIELDS)])
            .header("X-Upload-Content-Type", content_type)
            .header("X-Upload-Content-Length", size)
            .json(&json!({ "name": name, "parents": [parent_id] }))
            .send()
            .await?
            .error_for_status()?;
        let location = session
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| eyre!("Drive did not return an upload location"))?
            .to_string();
        Ok(self
            .http
            .put(location)
            .header(header::CONTENT_TYPE, content_type)
            .header(header::CONTENT_LENGTH, size)
            .body(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }

    fn get(&self, url: &str) -> reqwest::RequestBuilder {
        self.http.get(url).bearer_auth(&self.token)
    }
}
