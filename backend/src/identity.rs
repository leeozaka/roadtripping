use crate::ApiError;
use axum::http::{HeaderMap, header};
use serde::Deserialize;

#[derive(Clone)]
pub struct Keycloak {
    client: reqwest::Client,
    issuer: String,
    client_id: String,
    secret: String,
}

pub struct Identity {
    pub subject: String,
    pub token: String,
}

#[derive(Deserialize)]
struct Introspection {
    active: bool,
    sub: Option<String>,
    client_id: Option<String>,
    iss: Option<String>,
    typ: Option<String>,
}

#[derive(Deserialize)]
struct UserInfo {
    sub: String,
    email: Option<String>,
    email_verified: Option<bool>,
}

impl Keycloak {
    pub fn from_env() -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let Ok(issuer) = std::env::var("KEYCLOAK_ISSUER") else {
            return Ok(None);
        };
        let url = reqwest::Url::parse(&issuer)?;
        if (url.scheme() != "https"
            && !(url.scheme() == "http" && url.host_str() == Some("127.0.0.1")))
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
            || issuer.ends_with('/')
        {
            return Err(
                "KEYCLOAK_ISSUER must be an HTTPS realm URL or an HTTP realm on 127.0.0.1.".into(),
            );
        }
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(4))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        let client_id = std::env::var("KEYCLOAK_CLIENT_ID")?;
        let secret = std::env::var("KEYCLOAK_CLIENT_SECRET")?;
        if client_id.is_empty() || secret.is_empty() {
            return Err("Keycloak client ID and secret must be set.".into());
        }
        Ok(Some(Self {
            client,
            issuer,
            client_id,
            secret,
        }))
    }

    pub async fn available(&self) -> bool {
        #[derive(Deserialize)]
        struct Discovery {
            issuer: String,
        }
        async {
            self.client
                .get(format!("{}/.well-known/openid-configuration", self.issuer))
                .send()
                .await?
                .error_for_status()?
                .json::<Discovery>()
                .await
        }
        .await
        .is_ok_and(|metadata| metadata.issuer == self.issuer)
    }

    fn endpoint(&self, endpoint: &str) -> String {
        format!("{}/protocol/openid-connect/{endpoint}", self.issuer)
    }

    pub async fn authenticate(&self, headers: &HeaderMap) -> Result<Identity, ApiError> {
        let token = headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .filter(|value| !value.is_empty())
            .ok_or(ApiError::Unauthorized)?;
        let result: Introspection = self
            .client
            .post(self.endpoint("token/introspect"))
            .basic_auth(&self.client_id, Some(&self.secret))
            .form(&[("token", token), ("token_type_hint", "access_token")])
            .send()
            .await
            .map_err(|_| ApiError::IdentityUnavailable)?
            .error_for_status()
            .map_err(|_| ApiError::IdentityUnavailable)?
            .json()
            .await
            .map_err(|_| ApiError::IdentityUnavailable)?;
        if !result.active
            || result.client_id.as_deref() != Some(&self.client_id)
            || result.iss.as_deref() != Some(&self.issuer)
            || result.typ.as_deref() != Some("Bearer")
        {
            return Err(ApiError::Unauthorized);
        }
        let subject = result
            .sub
            .filter(|sub| !sub.is_empty())
            .ok_or(ApiError::Unauthorized)?;
        Ok(Identity {
            subject,
            token: token.to_owned(),
        })
    }

    pub async fn verified_email(&self, identity: &Identity) -> Result<Option<String>, ApiError> {
        let info: UserInfo = self
            .client
            .get(self.endpoint("userinfo"))
            .bearer_auth(&identity.token)
            .send()
            .await
            .map_err(|_| ApiError::IdentityUnavailable)?
            .error_for_status()
            .map_err(|_| ApiError::IdentityUnavailable)?
            .json()
            .await
            .map_err(|_| ApiError::IdentityUnavailable)?;
        if info.sub != identity.subject {
            return Err(ApiError::Unauthorized);
        }
        Ok(info
            .email
            .filter(|_| info.email_verified == Some(true))
            .map(|email| email.trim().to_lowercase()))
    }
}
