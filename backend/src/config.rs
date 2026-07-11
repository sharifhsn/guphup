use secrecy::{ExposeSecret, SecretString};
use std::{env, net::SocketAddr, str::FromStr};
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind: SocketAddr,
    pub database_url: SecretString,
    pub public_base_url: String,
    pub livekit_url: String,
    pub livekit_api_url: String,
    pub livekit_api_key: String,
    pub livekit_api_secret: SecretString,
    pub environment: Environment,
    pub dev_auth_enabled: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Environment {
    Local,
    Test,
    Staging,
    Production,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    Missing(&'static str),
    #[error("invalid {name}: {message}")]
    Invalid { name: &'static str, message: String },
    #[error("GUPHUP_DEV_AUTH may only be enabled in local or test")]
    InsecureDevAuth,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let environment = match env::var("GUPHUP_ENV")
            .unwrap_or_else(|_| "local".into())
            .as_str()
        {
            "local" => Environment::Local,
            "test" => Environment::Test,
            "staging" => Environment::Staging,
            "production" => Environment::Production,
            value => {
                return Err(ConfigError::Invalid {
                    name: "GUPHUP_ENV",
                    message: value.into(),
                });
            }
        };
        let dev_auth_enabled = env_bool("GUPHUP_DEV_AUTH", false)?;
        if dev_auth_enabled && !matches!(environment, Environment::Local | Environment::Test) {
            return Err(ConfigError::InsecureDevAuth);
        }
        let public_base_url =
            env::var("GUPHUP_PUBLIC_BASE_URL").unwrap_or_else(|_| "http://localhost:8080".into());
        if !public_base_url.starts_with("http://") && !public_base_url.starts_with("https://") {
            return Err(ConfigError::Invalid {
                name: "GUPHUP_PUBLIC_BASE_URL",
                message: "must use http:// or https://".into(),
            });
        }
        if environment == Environment::Production && !public_base_url.starts_with("https://") {
            return Err(ConfigError::Invalid {
                name: "GUPHUP_PUBLIC_BASE_URL",
                message: "production requires https://".into(),
            });
        }
        let livekit_url = required("LIVEKIT_URL")?;
        if !livekit_url.starts_with("ws://") && !livekit_url.starts_with("wss://") {
            return Err(ConfigError::Invalid {
                name: "LIVEKIT_URL",
                message: "must use ws:// or wss://".into(),
            });
        }
        if environment == Environment::Production && !livekit_url.starts_with("wss://") {
            return Err(ConfigError::Invalid {
                name: "LIVEKIT_URL",
                message: "production requires wss://".into(),
            });
        }
        let livekit_api_url = env::var("LIVEKIT_API_URL").unwrap_or_else(|_| livekit_url.clone());
        if !livekit_api_url.starts_with("ws://") && !livekit_api_url.starts_with("wss://") {
            return Err(ConfigError::Invalid {
                name: "LIVEKIT_API_URL",
                message: "must use ws:// or wss://".into(),
            });
        }
        if environment == Environment::Production && !livekit_api_url.starts_with("wss://") {
            return Err(ConfigError::Invalid {
                name: "LIVEKIT_API_URL",
                message: "production requires wss://".into(),
            });
        }
        let livekit_api_key = credential("LIVEKIT_API_KEY")?;
        let livekit_api_secret = credential("LIVEKIT_API_SECRET")?;
        Ok(Self {
            bind: parse("GUPHUP_BIND", "0.0.0.0:8080")?,
            database_url: required("DATABASE_URL")?.into(),
            public_base_url,
            livekit_url,
            livekit_api_url,
            livekit_api_key,
            livekit_api_secret: livekit_api_secret.into(),
            environment,
            dev_auth_enabled,
        })
    }

    pub fn database_url(&self) -> &str {
        self.database_url.expose_secret()
    }

    #[cfg(test)]
    pub fn test() -> Self {
        Self {
            bind: "127.0.0.1:0".parse().unwrap(),
            database_url: "postgres://unused".into(),
            public_base_url: "http://localhost".into(),
            livekit_url: "wss://livekit.invalid".into(),
            livekit_api_url: "wss://livekit.invalid".into(),
            livekit_api_key: "test-key".into(),
            livekit_api_secret: "test-secret".into(),
            environment: Environment::Test,
            dev_auth_enabled: true,
        }
    }
}

fn required(name: &'static str) -> Result<String, ConfigError> {
    env::var(name).map_err(|_| ConfigError::Missing(name))
}
fn credential(name: &'static str) -> Result<String, ConfigError> {
    credential_value(name, &required(name)?)
}
fn credential_value(name: &'static str, value: &str) -> Result<String, ConfigError> {
    if value == "generated-by-scripts-init-env" {
        return Err(ConfigError::Invalid {
            name,
            message: "run scripts/init-env.sh to generate a credential".into(),
        });
    }
    Ok(value.to_owned())
}
fn parse<T: FromStr>(name: &'static str, default: &str) -> Result<T, ConfigError>
where
    T::Err: std::fmt::Display,
{
    env::var(name)
        .unwrap_or_else(|_| default.into())
        .parse::<T>()
        .map_err(|e| ConfigError::Invalid {
            name,
            message: e.to_string(),
        })
}
fn env_bool(name: &'static str, default: bool) -> Result<bool, ConfigError> {
    match env::var(name).ok().as_deref() {
        None => Ok(default),
        Some("1" | "true" | "yes") => Ok(true),
        Some("0" | "false" | "no") => Ok(false),
        Some(v) => Err(ConfigError::Invalid {
            name,
            message: v.into(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn secret_debug_is_redacted() {
        assert!(!format!("{:?}", Config::test()).contains("test-secret"));
    }

    #[test]
    fn generated_placeholder_is_not_a_runtime_credential() {
        let error = credential_value("LIVEKIT_API_SECRET", "generated-by-scripts-init-env")
            .expect_err("placeholder must be rejected");
        assert!(matches!(error, ConfigError::Invalid { .. }));
    }
}
