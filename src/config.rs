use std::env;

pub enum ConfigurationVariable {
    Environment,
    HttpDomain,
    HttpPort,
    HttpProtocol,
    RelyingPartyId,
    RelyingPartyName,
    SessionKey,
    DbHost,
    DbPort,
    DbUser,
    DbName,
    DbPassword,
}

#[derive(PartialEq, Debug)]
pub enum Environment {
    Development,
    Production,
}

impl TryFrom<String> for Environment {
    type Error = String;

    fn try_from(value: String) -> Result<Environment, Self::Error> {
        match value.to_lowercase().as_str() {
            "development" => Ok(Environment::Development),
            "production" => Ok(Environment::Production),
            _ => Err(format!("Invalid environment name: {value}")),
        }
    }
}

impl From<&ConfigurationVariable> for String {
    fn from(value: &ConfigurationVariable) -> Self {
        use ConfigurationVariable::*;

        String::from(match *value {
            DbHost => "TBW_DB_HOST",
            DbName => "TBW_DB_NAME",
            DbPassword => "TBW_DB_PASSWORD",
            DbPort => "TBW_DB_PORT",
            DbUser => "TBW_DB_USER",
            Environment => "TBW_ENVIRONMENT",
            HttpDomain => "TBW_HTTP_DOMAIN",
            HttpPort => "TBW_HTTP_PORT",
            HttpProtocol => "TBW_HTTP_PROTOCOL",
            RelyingPartyId => "TBW_RELYING_PARTY_ID",
            RelyingPartyName => "TBW_RELYING_PARTY_NAME",
            SessionKey => "TBW_SESSION_KEY",
        })
    }
}

impl ConfigurationVariable {
    pub fn load(&self) -> Option<String> {
        let env_var: String = self.into();
        env::var(&env_var).ok()
    }
}
