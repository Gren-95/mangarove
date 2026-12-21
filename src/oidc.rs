//! Signing in through the reader's own identity provider (#2): Authelia, Authentik, Keycloak,
//! Pocket ID and others, by OpenID Connect's authorization code flow with PKCE, set up from the
//! provider's discovery document. It ends in a session of Mangarove's own (src/auth.rs); the
//! provider's tokens are checked and dropped, never kept.
//!
//! The provider is asked only when someone signs in, so a provider that is down never stops the
//! server, and sessions from before keep working.
use crate::locked::Locked;
use jsonwebtoken::{jwk::JwkSet, DecodingKey, Validation};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::Mutex, time::Duration};

/// How long a sign in may take at the provider.
const PATIENCE: i64 = 10 * 60;
/// Sign ins under way at once; more means someone is starting them on purpose.
const MOST_PENDING: usize = 50;

/// Why signing in through the provider did not work, as the login page says it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Problem {
    /// The provider did not answer, or not as expected.
    Down,
    /// The provider said no, or the person stopped.
    Refused,
    /// The answer belongs to no sign in started here, in this browser, lately.
    Stale,
    /// The provider's token is not right: signature, issuer, audience, expiry or nonce.
    Token,
    /// Signed in, but not in one of the allowed groups.
    Group,
}

impl Problem {
    pub fn code(self) -> &'static str {
        match self {
            Problem::Down => "down",
            Problem::Refused => "refused",
            Problem::Stale => "stale",
            Problem::Token => "token",
            Problem::Group => "group",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        [Problem::Down, Problem::Refused, Problem::Stale, Problem::Token, Problem::Group].into_iter().find(|p| p.code() == code)
    }
}

#[derive(Deserialize, Clone)]
struct Discovery {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    jwks_uri: String,
    #[serde(default)]
    userinfo_endpoint: Option<String>,
    #[serde(default)]
    token_endpoint_auth_methods_supported: Vec<String>,
}

struct Pending {
    nonce: String,
    verifier: String,
    next: String,
    at: i64,
}

#[derive(Deserialize)]
struct Claims {
    sub: String,
    #[serde(default)]
    nonce: Option<String>,
    #[serde(default)]
    preferred_username: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    groups: Option<serde_json::Value>,
}

pub struct Oidc {
    issuer: String,
    client_id: String,
    client_secret: String,
    redirect_uri: String,
    allowed_groups: Vec<String>,
    /// The provider's name on the login page's button.
    pub name: String,
    http: reqwest::Client,
    discovery: Mutex<Option<Discovery>>,
    keys: Mutex<Option<JwkSet>>,
    pending: Mutex<HashMap<String, Pending>>,
}

impl Oidc {
    /// What sessions depend on: another provider, client or allowed groups ends them (`auth`).
    pub fn fingerprint(&self) -> String {
        format!("{}|{}|{}", self.issuer, self.client_id, self.allowed_groups.join(","))
    }
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

fn random_hex() -> Result<String, Problem> {
    use aws_lc_rs::rand::SecureRandom;
    let mut bytes = [0u8; 32];
    aws_lc_rs::rand::SystemRandom::new().fill(&mut bytes).map_err(|_| Problem::Down)?;
    Ok(crate::privacy::hex(&bytes))
}

/// Base64 for addresses, without padding, as PKCE wants it.
fn base64url(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..=chunk.len() {
            out.push(char::from(LETTERS[((n >> (18 - 6 * i)) & 63) as usize]));
        }
    }
    out
}

/// The PKCE challenge of a verifier (S256).
fn challenge(verifier: &str) -> String {
    base64url(&Sha256::digest(verifier.as_bytes()))
}

/// Sets it up from its settings: none without `OIDC_ISSUER`; refused without a client id or
/// `PUBLIC_URL`, which the provider sends the browser back to.
pub fn start(
    issuer: &str,
    client_id: &str,
    client_secret: &str,
    public_url: &str,
    groups: &str,
    name: &str,
) -> Result<Option<Oidc>, String> {
    if issuer.is_empty() {
        return Ok(None);
    }
    if client_id.is_empty() {
        return Err("OIDC_ISSUER is set, OIDC_CLIENT_ID is not".into());
    }
    if !public_url.starts_with("http") {
        return Err("signing in through OIDC_ISSUER needs PUBLIC_URL, the address the provider sends the browser back to".into());
    }
    let issuer = issuer.trim_end_matches('/').to_string();
    let host = reqwest::Url::parse(&issuer).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_else(|| issuer.clone());
    Ok(Some(Oidc {
        name: if name.is_empty() { host } else { name.to_string() },
        redirect_uri: format!("{}/login/oidc/callback", public_url.trim_end_matches('/')),
        allowed_groups: groups.split(',').map(str::trim).filter(|g| !g.is_empty()).map(String::from).collect(),
        client_id: client_id.to_string(),
        client_secret: client_secret.to_string(),
        http: crate::http_client(reqwest::Client::builder().timeout(Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none())),
        issuer,
        discovery: Mutex::default(),
        keys: Mutex::default(),
        pending: Mutex::default(),
    }))
}

impl Oidc {
    /// The discovery document, asked once it is needed and kept after it was read.
    async fn discovery(&self) -> Result<Discovery, Problem> {
        if let Some(known) = self.discovery.locked().clone() {
            return Ok(known);
        }
        let address = format!("{}/.well-known/openid-configuration", self.issuer);
        let found: Discovery = self.get_json(&address).await?;
        if found.issuer.trim_end_matches('/') != self.issuer {
            eprintln!("oidc: the discovery document names issuer {}, not {}", found.issuer, self.issuer);
            return Err(Problem::Down);
        }
        *self.discovery.locked() = Some(found.clone());
        Ok(found)
    }

    async fn get_json<T: serde::de::DeserializeOwned>(&self, address: &str) -> Result<T, Problem> {
        let reply = self.http.get(address).send().await.map_err(|e| {
            eprintln!("oidc: {address}: {}", e.without_url());
            Problem::Down
        })?;
        if !reply.status().is_success() {
            eprintln!("oidc: {address}: {}", reply.status());
            return Err(Problem::Down);
        }
        reply.json().await.map_err(|e| {
            eprintln!("oidc: {address}: {}", e.without_url());
            Problem::Down
        })
    }

    /// Where to send the browser to sign in, and the state that comes back with it.
    pub async fn begin(&self, next: &str) -> Result<(String, String), Problem> {
        let discovery = self.discovery().await?;
        let (state, nonce, verifier) = (random_hex()?, random_hex()?, random_hex()?);
        let mut scope = String::from("openid profile email");
        if !self.allowed_groups.is_empty() {
            scope.push_str(" groups");
        }
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("response_type", "code")
            .append_pair("client_id", &self.client_id)
            .append_pair("redirect_uri", &self.redirect_uri)
            .append_pair("scope", &scope)
            .append_pair("state", &state)
            .append_pair("nonce", &nonce)
            .append_pair("code_challenge", &challenge(&verifier))
            .append_pair("code_challenge_method", "S256")
            .finish();
        let at = now();
        let mut pending = self.pending.locked();
        pending.retain(|_, p| at - p.at < PATIENCE);
        // Full: the oldest sign in makes room, so strangers opening many cannot block the owner's.
        while pending.len() >= MOST_PENDING {
            let Some(oldest) = pending.iter().min_by_key(|(_, p)| p.at).map(|(state, _)| state.clone()) else { break };
            pending.remove(&oldest);
        }
        pending.insert(state.clone(), Pending { nonce, verifier, next: next.to_string(), at });
        let joiner = if discovery.authorization_endpoint.contains('?') { '&' } else { '?' };
        Ok((format!("{}{joiner}{query}", discovery.authorization_endpoint), state))
    }

    /// The end of a sign in: the name of who signed in, and where to go.
    pub async fn finish(&self, code: &str, state: &str) -> Result<(String, String), Problem> {
        let started = self.pending.locked().remove(state).filter(|p| now() - p.at < PATIENCE).ok_or(Problem::Stale)?;
        let discovery = self.discovery().await?;
        let mut form = vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.redirect_uri),
            ("code_verifier", &started.verifier),
            ("client_id", &self.client_id),
        ];
        // The client's secret as the provider wants it: in a Basic header unless it only takes it in the form.
        let methods = &discovery.token_endpoint_auth_methods_supported;
        let in_form = !self.client_secret.is_empty()
            && methods.iter().any(|m| m == "client_secret_post")
            && !methods.iter().any(|m| m == "client_secret_basic");
        if in_form {
            form.push(("client_secret", &self.client_secret));
        }
        let body = form_urlencoded::Serializer::new(String::new()).extend_pairs(form).finish();
        let mut request = self.http.post(&discovery.token_endpoint).header("content-type", "application/x-www-form-urlencoded").body(body);
        if !self.client_secret.is_empty() && !in_form {
            request = request.basic_auth(
                form_urlencoded::byte_serialize(self.client_id.as_bytes()).collect::<String>(),
                Some(form_urlencoded::byte_serialize(self.client_secret.as_bytes()).collect::<String>()),
            );
        }
        let reply = request.send().await.map_err(|e| {
            eprintln!("oidc: token: {}", e.without_url());
            Problem::Down
        })?;
        let status = reply.status();
        let answer: serde_json::Value = reply.json().await.unwrap_or_default();
        if !status.is_success() {
            eprintln!("oidc: token: {status} {}", answer["error"].as_str().unwrap_or(""));
            return Err(if status.is_client_error() { Problem::Refused } else { Problem::Down });
        }
        let token = answer["id_token"].as_str().ok_or(Problem::Token)?;
        let mut claims = self.check(token, &discovery).await?;
        if claims.nonce.as_deref() != Some(started.nonce.as_str()) {
            eprintln!("oidc: the token's nonce is not this sign in's");
            return Err(Problem::Token);
        }
        // Some providers, such as Authelia since 4.39, keep the ID token short: the name and the
        // groups then come from the userinfo endpoint, for the same person.
        let wants_groups = !self.allowed_groups.is_empty() && claims.groups.is_none();
        let wants_name = claims.preferred_username.is_none() && claims.name.is_none() && claims.email.is_none();
        if let (true, Some(endpoint), Some(access)) =
            (wants_groups || wants_name, &discovery.userinfo_endpoint, answer["access_token"].as_str())
        {
            self.fill_from_userinfo(&mut claims, endpoint, access).await?;
        }
        if !self.allowed_groups.is_empty() && !self.in_allowed_group(claims.groups.as_ref()) {
            eprintln!("oidc: {} is in none of OIDC_ALLOWED_GROUPS", claims.sub);
            return Err(Problem::Group);
        }
        let name = claims.preferred_username.or(claims.name).or(claims.email).unwrap_or(claims.sub);
        Ok((name, started.next))
    }

    async fn fill_from_userinfo(&self, claims: &mut Claims, endpoint: &str, access: &str) -> Result<(), Problem> {
        let reply = self.http.get(endpoint).bearer_auth(access).send().await.map_err(|e| {
            eprintln!("oidc: userinfo: {}", e.without_url());
            Problem::Down
        })?;
        if !reply.status().is_success() {
            eprintln!("oidc: userinfo: {}", reply.status());
            return Err(Problem::Down);
        }
        let info: serde_json::Value = reply.json().await.map_err(|_| Problem::Token)?;
        if info["sub"].as_str() != Some(claims.sub.as_str()) {
            eprintln!("oidc: userinfo is for someone else than the token");
            return Err(Problem::Token);
        }
        let text = |key: &str| info[key].as_str().map(str::to_string);
        claims.preferred_username = claims.preferred_username.take().or_else(|| text("preferred_username"));
        claims.name = claims.name.take().or_else(|| text("name"));
        claims.email = claims.email.take().or_else(|| text("email"));
        if claims.groups.is_none() && !info["groups"].is_null() {
            claims.groups = Some(info["groups"].clone());
        }
        Ok(())
    }

    fn in_allowed_group(&self, groups: Option<&serde_json::Value>) -> bool {
        let names: Vec<&str> = match groups {
            Some(serde_json::Value::Array(list)) => list.iter().filter_map(|g| g.as_str()).collect(),
            Some(serde_json::Value::String(one)) => vec![one.as_str()],
            _ => Vec::new(),
        };
        names.iter().any(|g| self.allowed_groups.iter().any(|allowed| allowed == g))
    }

    /// The token's signature by one of the provider's keys, its issuer, audience and expiry.
    async fn check(&self, token: &str, discovery: &Discovery) -> Result<Claims, Problem> {
        let header = jsonwebtoken::decode_header(token).map_err(|e| {
            eprintln!("oidc: token: {e}");
            Problem::Token
        })?;
        use jsonwebtoken::Algorithm::*;
        if !matches!(header.alg, RS256 | RS384 | RS512 | PS256 | PS384 | PS512 | ES256 | ES384 | EdDSA) {
            eprintln!("oidc: token signed with {:?}, which is not taken", header.alg);
            return Err(Problem::Token);
        }
        let key = match self.key(header.kid.as_deref(), discovery, false).await? {
            Some(key) => key,
            // A key not seen yet: the provider may have a new one.
            None => self.key(header.kid.as_deref(), discovery, true).await?.ok_or(Problem::Token)?,
        };
        let mut validation = Validation::new(header.alg);
        validation.set_issuer(&[&discovery.issuer]);
        validation.set_audience(&[&self.client_id]);
        validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        validation.leeway = 60;
        jsonwebtoken::decode::<Claims>(token, &key, &validation).map(|data| data.claims).map_err(|e| {
            eprintln!("oidc: token: {e}");
            Problem::Token
        })
    }

    async fn key(&self, kid: Option<&str>, discovery: &Discovery, fresh: bool) -> Result<Option<DecodingKey>, Problem> {
        if fresh || self.keys.locked().is_none() {
            let set: JwkSet = self.get_json(&discovery.jwks_uri).await?;
            *self.keys.locked() = Some(set);
        }
        let keys = self.keys.locked();
        let Some(set) = keys.as_ref() else { return Ok(None) };
        let found = match kid {
            Some(kid) => set.find(kid),
            None if set.keys.len() == 1 => set.keys.first(),
            None => None,
        };
        Ok(found.and_then(|jwk| DecodingKey::from_jwk(jwk).ok()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_is_the_one_of_rfc_7636() {
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        assert_eq!(base64url(b"f"), "Zg");
        assert_eq!(base64url(b"fo"), "Zm8");
        assert_eq!(base64url(b"foo"), "Zm9v");
    }

    #[test]
    fn settings_are_checked() {
        assert!(start("", "", "", "", "", "").expect("no login").is_none());
        assert!(start("https://id.example", "", "", "https://m.example", "", "").is_err());
        assert!(start("https://id.example", "mangarove", "", "", "", "").is_err());
        let oidc =
            start("https://id.example/", "mangarove", "s", "https://m.example/manga/", "readers, admins", "").expect("set up").expect("on");
        assert_eq!(oidc.redirect_uri, "https://m.example/manga/login/oidc/callback");
        assert_eq!(oidc.issuer, "https://id.example");
        assert_eq!(oidc.name, "id.example");
        assert_eq!(oidc.allowed_groups, ["readers", "admins"]);
        assert!(oidc.in_allowed_group(Some(&serde_json::json!(["x", "admins"]))));
        assert!(!oidc.in_allowed_group(Some(&serde_json::json!(["x"]))) && !oidc.in_allowed_group(None));
    }

    #[test]
    fn problems_go_through_the_address_and_back() {
        for problem in [Problem::Down, Problem::Refused, Problem::Stale, Problem::Token, Problem::Group] {
            assert_eq!(Problem::from_code(problem.code()), Some(problem));
        }
        assert_eq!(Problem::from_code("anything"), None);
    }
}
