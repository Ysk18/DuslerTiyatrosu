//! [`S3PhotoStore`]: photo files in an S3-compatible bucket (production: the private Supabase
//! Storage bucket `profile-photos`, issue #52, ADR 0004).
//!
//! Requests use **path-style** URLs (`{endpoint}/{bucket}/{key}`), which Supabase's S3 endpoint
//! needs, and are signed with AWS Signature Version 4 by hand (no AWS SDK). The endpoint may carry
//! a path prefix (Supabase: `https://<ref>.storage.supabase.co/storage/v1/s3`); it is part of the
//! signed path. The bucket stays private: the API reads a photo and serves it only after the
//! privacy check, so no public or signed URL is ever handed out.

use std::{fmt, time::Duration};

use async_trait::async_trait;
use axum::body::Bytes;
use hmac::{Hmac, KeyInit, Mac};
use kernel::AppError;
use reqwest::{Method, StatusCode, Url};
use sha2::{Digest, Sha256};
use time::{OffsetDateTime, UtcOffset, format_description::well_known::Rfc3339};

use super::PhotoStore;

/// Most `ListObjectsV2` pages one clean-up reads (1000 keys each); the rest waits for the next run.
const MAX_LIST_PAGES: usize = 100;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Uploads are at most 5 MB.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Where the bucket is and the keys to reach it (`services/api` reads them from `S3_*`).
/// `Debug` hides both keys.
#[derive(Clone, PartialEq, Eq)]
pub struct S3Settings {
    /// `http(s)://host[:port][/path prefix]`, without the bucket.
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl S3Settings {
    /// Checks that `endpoint` is an `http(s)://` URL with a host (`services/api` refuses to start
    /// otherwise).
    pub fn check_endpoint(&self) -> Result<(), String> {
        Base::parse(&self.endpoint, &self.bucket).map(|_| ())
    }
}

impl fmt::Debug for S3Settings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("S3Settings")
            .field("endpoint", &self.endpoint)
            .field("region", &self.region)
            .field("bucket", &self.bucket)
            .field("access_key_id", &"[redacted]")
            .field("secret_access_key", &"[redacted]")
            .finish()
    }
}

/// The endpoint split for requests and signing.
struct Base {
    /// `scheme://host[:port]`.
    origin: String,
    /// The `Host` header reqwest sends: host, and the port when it is not the scheme's default.
    host: String,
    /// The bucket's path, encoded: the endpoint's prefix and `/{bucket}`.
    bucket_path: String,
}

impl Base {
    fn parse(endpoint: &str, bucket: &str) -> Result<Self, String> {
        let url = Url::parse(endpoint).map_err(|_| "S3 endpoint is not a URL".to_owned())?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err("S3 endpoint is not http(s)".to_owned());
        }
        let host_name = url.host_str().ok_or("S3 endpoint has no host")?;
        let host = match url.port() {
            Some(port) => format!("{host_name}:{port}"),
            None => host_name.to_owned(),
        };
        let mut bucket_path = String::new();
        for segment in url.path().split('/').filter(|s| !s.is_empty()) {
            bucket_path.push('/');
            bucket_path.push_str(&uri_encode(&percent_decode(segment)));
        }
        bucket_path.push('/');
        bucket_path.push_str(&uri_encode(bucket.as_bytes()));
        Ok(Self {
            origin: format!("{}://{host}", url.scheme()),
            host,
            bucket_path,
        })
    }
}

/// Photo files in an S3-compatible bucket. See the module doc.
pub struct S3PhotoStore {
    http: reqwest::Client,
    /// An endpoint that does not parse fails every request (config checks it at startup).
    base: Result<Base, String>,
    region: String,
    access_key_id: String,
    secret_access_key: String,
}

impl S3PhotoStore {
    pub fn new(settings: S3Settings) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .build()
            .unwrap_or_else(|error| {
                tracing::error!(%error, "S3 client settings refused, using defaults");
                reqwest::Client::new()
            });
        Self {
            http,
            base: Base::parse(&settings.endpoint, &settings.bucket),
            region: settings.region,
            access_key_id: settings.access_key_id,
            secret_access_key: settings.secret_access_key,
        }
    }

    /// Sends one signed request. `key` names the object (`None`: the bucket itself).
    async fn send(
        &self,
        operation: &'static str,
        method: Method,
        key: Option<&str>,
        query: &[(&str, &str)],
        content_type: Option<&str>,
        body: Bytes,
    ) -> Result<reqwest::Response, AppError> {
        let log_key = key.unwrap_or("");
        let base = self.base.as_ref().map_err(|reason| {
            tracing::error!(operation, key = log_key, reason, "S3 endpoint unusable");
            AppError::internal(format!("S3 {operation} failed"))
        })?;

        let mut path = base.bucket_path.clone();
        if let Some(key) = key {
            path.push('/');
            path.push_str(&uri_encode(key.as_bytes()));
        }
        let canonical_query = canonical_query(query);
        let mut url = format!("{}{path}", base.origin);
        if !canonical_query.is_empty() {
            url.push('?');
            url.push_str(&canonical_query);
        }

        let payload_hash = hex::encode(Sha256::digest(&body));
        let amz_date = amz_date(OffsetDateTime::now_utc());
        let mut headers = vec![
            ("host", base.host.as_str()),
            ("x-amz-content-sha256", payload_hash.as_str()),
            ("x-amz-date", amz_date.as_str()),
        ];
        if let Some(content_type) = content_type {
            headers.push(("content-type", content_type));
        }
        let authorization = authorization(
            &Credentials {
                access_key_id: &self.access_key_id,
                secret_access_key: &self.secret_access_key,
                region: &self.region,
            },
            &amz_date,
            &CanonicalRequest {
                method: method.as_str(),
                uri: &path,
                query: &canonical_query,
                headers: &headers,
                payload_hash: &payload_hash,
            },
        );

        let mut request = self
            .http
            .request(method, url)
            .header("x-amz-content-sha256", &payload_hash)
            .header("x-amz-date", &amz_date)
            .header("authorization", authorization);
        if let Some(content_type) = content_type {
            request = request.header("content-type", content_type);
        }
        request.body(body).send().await.map_err(|error| {
            tracing::error!(operation, key = log_key, %error, "S3 request failed");
            AppError::internal(format!("S3 {operation} failed"))
        })
    }

    /// Logs an unexpected answer (operation, key, status and S3's error code, never a header)
    /// and turns it into `Internal`.
    async fn unexpected(
        operation: &'static str,
        key: &str,
        response: reqwest::Response,
    ) -> AppError {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        let code = tag(&body, "Code").unwrap_or("");
        tracing::error!(operation, key, %status, code, "S3 answered with an error");
        AppError::internal(format!("S3 {operation} failed: {status}"))
    }
}

#[async_trait]
impl PhotoStore for S3PhotoStore {
    async fn put(&self, key: &str, content_type: &str, bytes: Bytes) -> Result<(), AppError> {
        let response = self
            .send(
                "put",
                Method::PUT,
                Some(key),
                &[],
                Some(content_type),
                bytes,
            )
            .await?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(Self::unexpected("put", key, response).await)
        }
    }

    async fn get(&self, key: &str) -> Result<Option<Bytes>, AppError> {
        let response = self
            .send("get", Method::GET, Some(key), &[], None, Bytes::new())
            .await?;
        match response.status() {
            StatusCode::OK => response.bytes().await.map(Some).map_err(|error| {
                tracing::error!(operation = "get", key, %error, "S3 body not read");
                AppError::internal("S3 get failed")
            }),
            StatusCode::NOT_FOUND => Ok(None),
            status @ (StatusCode::BAD_REQUEST | StatusCode::FORBIDDEN) => {
                let body = response.text().await.unwrap_or_default();
                let code = tag(&body, "Code").unwrap_or("");
                if code == "NoSuchKey" {
                    Ok(None)
                } else {
                    tracing::error!(operation = "get", key, %status, code, "S3 answered with an error");
                    Err(AppError::internal(format!("S3 get failed: {status}")))
                }
            }
            _ => Err(Self::unexpected("get", key, response).await),
        }
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        let response = self
            .send("delete", Method::DELETE, Some(key), &[], None, Bytes::new())
            .await?;
        if response.status().is_success() || response.status() == StatusCode::NOT_FOUND {
            Ok(())
        } else {
            Err(Self::unexpected("delete", key, response).await)
        }
    }

    async fn keys_older_than(&self, age: Duration) -> Result<Vec<String>, AppError> {
        let cutoff = OffsetDateTime::now_utc() - age;
        let mut keys = Vec::new();
        let mut token: Option<String> = None;
        for _ in 0..MAX_LIST_PAGES {
            let mut query = vec![("list-type", "2")];
            if let Some(token) = &token {
                query.push(("continuation-token", token.as_str()));
            }
            let response = self
                .send("list", Method::GET, None, &query, None, Bytes::new())
                .await?;
            if !response.status().is_success() {
                return Err(Self::unexpected("list", "", response).await);
            }
            let xml = response.text().await.map_err(|error| {
                tracing::error!(operation = "list", %error, "S3 body not read");
                AppError::internal("S3 list failed")
            })?;
            let page = parse_list(&xml);
            for (key, modified) in page.objects {
                match OffsetDateTime::parse(&modified, &Rfc3339) {
                    Ok(modified) if modified <= cutoff => keys.push(key),
                    Ok(_) => {}
                    Err(_) => {
                        tracing::warn!(key, modified, "S3 LastModified not understood, kept");
                    }
                }
            }
            match page.next {
                Some(next) => token = Some(next),
                None => return Ok(keys),
            }
        }
        tracing::warn!(
            pages = MAX_LIST_PAGES,
            "S3 bucket listing cut short, the next clean-up continues"
        );
        Ok(keys)
    }
}

/// What signs a request.
struct Credentials<'a> {
    access_key_id: &'a str,
    secret_access_key: &'a str,
    region: &'a str,
}

/// The parts of a request SigV4 signs. `uri` and `query` are already encoded; `headers` have
/// lower-case names, every one of them is signed.
struct CanonicalRequest<'a> {
    method: &'a str,
    uri: &'a str,
    query: &'a str,
    headers: &'a [(&'a str, &'a str)],
    payload_hash: &'a str,
}

/// The `Authorization` header (AWS Signature Version 4, service `s3`) for a request sent at
/// `amz_date` (`YYYYMMDD'T'HHMMSS'Z'`).
fn authorization(credentials: &Credentials, amz_date: &str, request: &CanonicalRequest) -> String {
    let mut headers: Vec<(&str, &str)> = request.headers.to_vec();
    headers.sort_by(|a, b| a.0.cmp(b.0));
    let canonical_headers: String = headers
        .iter()
        .map(|(name, value)| format!("{name}:{}\n", value.trim()))
        .collect();
    let signed_headers = headers
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(";");
    let canonical_request = format!(
        "{}\n{}\n{}\n{canonical_headers}\n{signed_headers}\n{}",
        request.method, request.uri, request.query, request.payload_hash
    );

    let date = amz_date.get(..8).unwrap_or(amz_date);
    let scope = format!("{date}/{}/s3/aws4_request", credentials.region);
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        hex::encode(Sha256::digest(canonical_request.as_bytes()))
    );

    let secret = format!("AWS4{}", credentials.secret_access_key);
    let key = hmac(secret.as_bytes(), date.as_bytes());
    let key = hmac(&key, credentials.region.as_bytes());
    let key = hmac(&key, b"s3");
    let key = hmac(&key, b"aws4_request");
    let signature = hex::encode(hmac(&key, string_to_sign.as_bytes()));

    format!(
        "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
        credentials.access_key_id
    )
}

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("HMAC takes any key size");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

/// `YYYYMMDD'T'HHMMSS'Z'` in UTC.
fn amz_date(at: OffsetDateTime) -> String {
    let at = at.to_offset(UtcOffset::UTC);
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    )
}

/// S3's URI encoding: every byte but `A-Z a-z 0-9 - . _ ~` as `%XX`.
fn uri_encode(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len());
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// Undoes `%XX` (the endpoint path as `Url` gives it), so it is encoded once, S3's way.
fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(byte) = bytes
                .get(i + 1..i + 3)
                .and_then(|hex| std::str::from_utf8(hex).ok())
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            decoded.push(byte);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    decoded
}

/// The query string, sorted by name, names and values encoded (the same text is sent and signed).
fn canonical_query(query: &[(&str, &str)]) -> String {
    let mut pairs: Vec<(String, String)> = query
        .iter()
        .map(|(name, value)| (uri_encode(name.as_bytes()), uri_encode(value.as_bytes())))
        .collect();
    pairs.sort();
    pairs
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("&")
}

/// One `ListObjectsV2` page: `(key, LastModified)` pairs and the next page's token.
#[derive(Debug, PartialEq, Eq)]
struct ListPage {
    objects: Vec<(String, String)>,
    next: Option<String>,
}

fn parse_list(xml: &str) -> ListPage {
    let mut objects = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<Contents>") {
        let after = &rest[start + "<Contents>".len()..];
        let Some(end) = after.find("</Contents>") else {
            break;
        };
        let contents = &after[..end];
        if let (Some(key), Some(modified)) = (tag(contents, "Key"), tag(contents, "LastModified")) {
            objects.push((unescape(key), unescape(modified)));
        }
        rest = &after[end..];
    }
    let truncated = tag(xml, "IsTruncated").is_some_and(|value| value.trim() == "true");
    let next = tag(xml, "NextContinuationToken")
        .filter(|_| truncated)
        .map(unescape)
        .filter(|token| !token.is_empty());
    ListPage { objects, next }
}

/// The text of the first `<name>…</name>`.
fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(&xml[start..end])
}

/// XML's five named entities; `&amp;` last so `&amp;lt;` stays `&lt;`.
fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AWS's published example ("Signature Calculations for the Authorization Header: GET
    /// Object"). The key pair is AWS's documentation example, not a secret.
    #[test]
    fn signs_the_aws_get_object_example() {
        let empty_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let authorization = authorization(
            &Credentials {
                access_key_id: "AKIAIOSFODNN7EXAMPLE",
                secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
                region: "us-east-1",
            },
            "20130524T000000Z",
            &CanonicalRequest {
                method: "GET",
                uri: "/test.txt",
                query: "",
                headers: &[
                    ("x-amz-date", "20130524T000000Z"),
                    ("host", "examplebucket.s3.amazonaws.com"),
                    ("range", "bytes=0-9"),
                    ("x-amz-content-sha256", empty_hash),
                ],
                payload_hash: empty_hash,
            },
        );
        assert_eq!(
            authorization,
            "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request, \
             SignedHeaders=host;range;x-amz-content-sha256;x-amz-date, \
             Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        );
    }

    #[test]
    fn dates_are_basic_iso_8601_in_utc() {
        let at = OffsetDateTime::parse("2013-05-24T03:04:05+03:00", &Rfc3339).unwrap();
        assert_eq!(amz_date(at), "20130524T000405Z");
    }

    #[test]
    fn paths_and_queries_are_encoded_the_s3_way() {
        assert_eq!(uri_encode(b"a b/c+~d.e_f-g"), "a%20b%2Fc%2B~d.e_f-g");
        assert_eq!(percent_decode("a%20b%zz%2"), b"a b%zz%2");
        assert_eq!(
            canonical_query(&[("list-type", "2"), ("continuation-token", "a/b=")]),
            "continuation-token=a%2Fb%3D&list-type=2"
        );
        let base = Base::parse(
            "https://ref.storage.supabase.co/storage/v1/s3/",
            "profile-photos",
        )
        .unwrap();
        assert_eq!(base.origin, "https://ref.storage.supabase.co");
        assert_eq!(base.host, "ref.storage.supabase.co");
        assert_eq!(base.bucket_path, "/storage/v1/s3/profile-photos");
        let local = Base::parse("http://127.0.0.1:9000", "b").unwrap();
        assert_eq!(local.host, "127.0.0.1:9000");
        assert_eq!(local.bucket_path, "/b");
        assert!(Base::parse("ftp://x", "b").is_err());
    }

    #[test]
    fn a_list_page_gives_keys_dates_and_the_next_token() {
        let xml = "<ListBucketResult><IsTruncated>true</IsTruncated>\
            <Contents><Key>a&amp;b.jpg</Key><LastModified>2026-01-01T00:00:00.000Z</LastModified></Contents>\
            <Contents><Key>c.png</Key><LastModified>2026-02-01T00:00:00.000Z</LastModified></Contents>\
            <NextContinuationToken>t&lt;1</NextContinuationToken></ListBucketResult>";
        assert_eq!(
            parse_list(xml),
            ListPage {
                objects: vec![
                    ("a&b.jpg".into(), "2026-01-01T00:00:00.000Z".into()),
                    ("c.png".into(), "2026-02-01T00:00:00.000Z".into()),
                ],
                next: Some("t<1".into()),
            }
        );
        let last = "<ListBucketResult><IsTruncated>false</IsTruncated></ListBucketResult>";
        assert_eq!(parse_list(last).next, None);
        assert_eq!(unescape("&amp;lt;&quot;&apos;&gt;"), "&lt;\"'>");
    }
}
