use std::{collections::HashMap, time::Duration};

use futures::TryStreamExt;
use tokio::io::AsyncReadExt;

use opendal::{
    ErrorKind, Operator,
    services::{Memory, S3},
};

use crate::config::setting::S3Setting;

#[derive(Clone, Debug)]
pub struct PresignedUpload {
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, String>,
}

#[derive(Clone, Debug)]
pub struct ObjectInfo {
    pub size: u64,
    pub content_type: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Storage {
    operator: Operator,
    public_url: String,
}

impl Storage {
    pub fn s3(setting: &S3Setting) -> eyre::Result<Self> {
        let builder = S3::default()
            .endpoint(&setting.endpoint)
            .region(&setting.region)
            .bucket(&setting.bucket)
            .access_key_id(&setting.access_key)
            .secret_access_key(&setting.secret_key)
            .disable_config_load();

        Ok(Self {
            operator: Operator::new(builder)?,
            public_url: setting.public_url.clone(),
        })
    }

    pub fn memory(public_url: &str) -> eyre::Result<Self> {
        Ok(Self {
            operator: Operator::new(Memory::default())?,
            public_url: public_url.trim_end_matches('/').to_string(),
        })
    }

    pub fn operator(&self) -> &Operator {
        &self.operator
    }

    pub fn url_of(&self, key: &str) -> String {
        format!("{}/{}", self.public_url, key)
    }

    pub fn key_of(&self, url: &str) -> Option<String> {
        url.strip_prefix(&format!("{}/", self.public_url))
            .map(str::to_string)
    }

    pub async fn presign_upload(
        &self,
        key: &str,
        content_type: &str,
        expires_in: Duration,
    ) -> eyre::Result<PresignedUpload> {
        // Memory backend (tests) cannot sign, so the public URL stands in.
        if !self.operator.info().capability().presign_write {
            return Ok(PresignedUpload {
                method: "PUT".to_string(),
                url: self.url_of(key),
                headers: HashMap::from([("content-type".to_string(), content_type.to_string())]),
            });
        }

        let request = self
            .operator
            .presign_write_with(key, expires_in)
            .content_type(content_type)
            .await?;
        let headers = request
            .header()
            .iter()
            .filter(|(name, _)| *name != http::header::HOST)
            .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_string())))
            .collect();

        Ok(PresignedUpload {
            method: request.method().to_string(),
            url: request.uri().to_string(),
            headers,
        })
    }

    pub async fn presign_download(
        &self,
        key: &str,
        file_name: &str,
        expires_in: Duration,
    ) -> eyre::Result<String> {
        if !self.operator.info().capability().presign_read {
            return Ok(self.url_of(key));
        }

        let request = self
            .operator
            .presign_read_with(key, expires_in)
            .override_content_disposition(&content_disposition(file_name))
            .await?;
        Ok(request.uri().to_string())
    }

    /// Short-lived link the browser renders inline, keeping the name for "save as".
    pub async fn presign_preview(
        &self,
        key: &str,
        file_name: Option<&str>,
        expires_in: Duration,
    ) -> eyre::Result<String> {
        if !self.operator.info().capability().presign_read {
            return Ok(self.url_of(key));
        }

        let disposition = file_name.map_or_else(|| "inline".to_string(), inline_disposition);
        let request = self
            .operator
            .presign_read_with(key, expires_in)
            .override_content_disposition(&disposition)
            .await?;
        Ok(request.uri().to_string())
    }

    pub async fn read(&self, key: &str) -> eyre::Result<Vec<u8>> {
        Ok(self.operator.read(key).await?.to_vec())
    }

    /// Streams an object into `out` without holding it in memory.
    pub async fn read_to(&self, key: &str, out: &mut impl std::io::Write) -> eyre::Result<()> {
        let mut stream = self
            .operator
            .reader(key)
            .await?
            .into_bytes_stream(..)
            .await?;
        while let Some(chunk) = stream.try_next().await? {
            out.write_all(&chunk)?;
        }
        Ok(())
    }

    /// Uploads a local file in parallel chunks, calling `on_progress` with the bytes sent; returns its size.
    pub async fn write_file<F, Fut>(
        &self,
        key: &str,
        path: &std::path::Path,
        content_type: &str,
        mut on_progress: F,
    ) -> eyre::Result<u64>
    where
        F: FnMut(u64) -> Fut,
        Fut: std::future::Future<Output = eyre::Result<()>>,
    {
        const CHUNK: usize = 8 * 1024 * 1024;
        let mut writer = self
            .operator
            .writer_with(key)
            .content_type(content_type)
            .chunk(CHUNK)
            .concurrent(4)
            .await?;
        let mut file = tokio::fs::File::open(path).await?;
        let mut size = 0;
        loop {
            let mut buf = Vec::with_capacity(CHUNK);
            let read = (&mut file).take(CHUNK as u64).read_to_end(&mut buf).await?;
            if read == 0 {
                break;
            }
            size += read as u64;
            writer.write(buf).await?;
            on_progress(size).await?;
        }
        writer.close().await?;
        Ok(size)
    }

    pub async fn write(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> eyre::Result<()> {
        self.operator
            .write_with(key, bytes)
            .content_type(content_type)
            .await?;
        Ok(())
    }

    pub async fn stat(&self, key: &str) -> eyre::Result<Option<ObjectInfo>> {
        match self.operator.stat(key).await {
            Ok(metadata) => Ok(Some(ObjectInfo {
                size: metadata.content_length(),
                content_type: metadata.content_type().map(str::to_string),
            })),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn delete(&self, key: &str) -> eyre::Result<()> {
        self.operator.delete(key).await?;
        Ok(())
    }
}

/// RFC 6266 attachment header that keeps non-ASCII file names intact.
pub fn content_disposition(file_name: &str) -> String {
    disposition("attachment", file_name)
}

pub fn inline_disposition(file_name: &str) -> String {
    disposition("inline", file_name)
}

fn disposition(kind: &str, file_name: &str) -> String {
    let ascii: String = file_name
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let encoded: String = file_name
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect();
    format!("{kind}; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")
}
