//! What goes to a vault with a sealed value: the fields that everybody may read, and the same fields as the bytes that the
//! seal is bound to. The vault makes these bytes anew from the fields, and if one of them differs, it can't open the seal.

use serde_json::{Map, Value, json};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

use crate::{
    address::Rule,
    place::Place,
    rows::FieldName,
    seal::{Sealed, ToSeal, What, push},
};

const ONE_PLACE: &str = "ck-secret-deposit-aad/v1";
const SEVERAL_PLACES: &str = "ck-secret-deposit-aad/v2";

/// Where a new secret may be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    Key {
        rules: Vec<Rule>,
        place: Place,
    },
    Login {
        sites: Vec<String>,
    },
    /// `sudo` as root, the only one that the form offers.
    Sudo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Contents {
    Secret {
        name: String,
        scope: Scope,
    },
    Service {
        provider: String,
        connect_ref: Option<String>,
        label: Option<String>,
        fields: Vec<FieldName>,
    },
}

/// One saving, as far as the vault may read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Deposit {
    pub id: String,
    /// The vault that it's for.
    pub member: String,
    pub contents: Contents,
}

impl Scope {
    fn kind(&self) -> &'static str {
        match self {
            Self::Key { .. } => "agent_api_key",
            Self::Login { .. } => "site_login",
            Self::Sudo => "local_program",
        }
    }

    /// The only place of a key, if it can stand in the short form. **One with a port can't:** the short form has bytes from
    /// before there were ports, and the seal has to be bound to the port, too. In the list of the vault it comes back in the
    /// short form all the same.
    fn only(&self) -> Option<(&Rule, &Place)> {
        match self {
            Self::Key { rules, place } => match rules.as_slice() {
                [one] if one.port.is_none() && !one.host.starts_with("*.") => Some((one, place)),
                _ => None,
            },
            _ => None,
        }
    }
}

impl Deposit {
    pub fn to_seal(&self, recipient: [u8; 32]) -> ToSeal {
        let (info, what): (&[u8], _) = match &self.contents {
            Contents::Secret { name, scope } => {
                let what = match scope {
                    Scope::Key { place, .. } => What::Key {
                        name: name.clone(),
                        place: place.clone(),
                    },
                    Scope::Login { .. } => What::Login,
                    Scope::Sudo => What::Sudo,
                };
                (b"cortexkit/claustrum/secret-deposit/v1", what)
            }
            Contents::Service { fields, .. } => {
                (b"ck-key-deposit/v1", What::Fields(fields.clone()))
            }
        };
        ToSeal {
            recipient,
            info,
            bound_to: self.bound_to(),
            what,
        }
    }

    /// The bytes that the seal is bound to.
    pub fn bound_to(&self) -> Vec<u8> {
        let (name, scope) = match &self.contents {
            Contents::Secret { name, scope } => (name, scope),
            Contents::Service { .. } => {
                // Compact JSON with the names in their order. None of the words needs an escape.
                return Value::Object(self.of_the_service())
                    .to_string()
                    .into_bytes();
            }
        };
        let mut all = Vec::new();
        let mut add = |field: &str| push(&mut all, field.as_bytes());
        let is_short = match scope {
            Scope::Key { .. } => scope.only().is_some(),
            Scope::Login { sites } => sites.len() == 1,
            Scope::Sudo => false,
        };
        add(if is_short { ONE_PLACE } else { SEVERAL_PLACES });
        [&self.id, &self.member, name]
            .into_iter()
            .for_each(|one| add(one));
        add(scope.kind());
        match scope {
            Scope::Key { rules, place } => {
                if !is_short {
                    add(&rules.len().to_string());
                }
                for rule in rules {
                    add(&rule.host);
                    add(&rule.path);
                    if let Some(port) = rule.port {
                        add(&port.to_string());
                    }
                }
                add(&place.wire());
            }
            Scope::Login { sites } => {
                if !is_short {
                    add(&sites.len().to_string());
                }
                sites.iter().for_each(|site| add(site));
            }
            Scope::Sudo => ["sudo", "sudo_password", "1", "root"]
                .into_iter()
                .for_each(add),
        }
        all
    }

    /// The members of `key.deposit` without the seal, in the order of their names.
    fn of_the_service(&self) -> Map<String, Value> {
        let mut all = Map::new();
        if let Contents::Service {
            provider,
            connect_ref,
            label,
            ..
        } = &self.contents
        {
            let members = [
                ("connect_ref", connect_ref.as_ref()),
                ("deposit_id", Some(&self.id)),
                ("label", label.as_ref()),
                ("member_id", Some(&self.member)),
                ("provider", Some(provider)),
            ];
            for (name, value) in members {
                if let Some(value) = value {
                    all.insert(name.to_owned(), value.as_str().into());
                }
            }
        }
        all
    }

    /// The parameters of the call, as a finished text. **From now on nobody changes a byte of it:** it goes out as it is, each
    /// time.
    pub fn params(&self, sealed: &Sealed) -> String {
        let mut all = self.of_the_service();
        if let Contents::Secret { name, scope } = &self.contents {
            let words = [
                ("deposit_id", self.id.as_str()),
                ("member_id", &self.member),
                ("name", name),
                ("kind", scope.kind()),
            ];
            for (name, value) in words {
                all.insert(name.to_owned(), value.into());
            }
            match scope {
                Scope::Key { rules, place } => {
                    if let Some((rule, _)) = scope.only() {
                        all.extend(members(rule));
                    } else {
                        let rules: Vec<Value> =
                            rules.iter().map(|rule| members(rule).into()).collect();
                        all.insert("rules".to_owned(), rules.into());
                    }
                    all.insert("location".to_owned(), place.wire().into());
                }
                Scope::Login { sites } => match sites.as_slice() {
                    [one] => {
                        all.insert("origin".to_owned(), one.as_str().into());
                    }
                    sites => {
                        all.insert("origins".to_owned(), json!(sites));
                    }
                },
                Scope::Sudo => {
                    all.insert("program".to_owned(), "sudo".into());
                    all.insert("use".to_owned(), "sudo_password".into());
                    all.insert("targets".to_owned(), json!([{"user": "root"}]));
                }
            }
        }
        let seal = [
            ("enc_b64url", &sealed.enc),
            ("ciphertext_b64url", &sealed.ciphertext),
        ];
        for (name, bytes) in seal {
            all.insert(name.to_owned(), URL_SAFE_NO_PAD.encode(bytes).into());
        }
        Value::Object(all).to_string()
    }
}

fn members(rule: &Rule) -> Map<String, Value> {
    let mut all = Map::new();
    all.insert("host".to_owned(), rule.host.as_str().into());
    if !rule.path.is_empty() {
        all.insert("path_prefix".to_owned(), rule.path.as_str().into());
    }
    if let Some(port) = rule.port {
        all.insert("port".to_owned(), port.into());
    }
    all
}

/// The samples that the form can't lead to: a login with the usual port written out, and keys of a service with a label or
/// without a connection. So they're compared here, below the crate's entrance.
#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::seal::{DepositKey, Typed, Values, seal};

    fn sample(path: &str) -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    fn bytes(hex: &Value) -> [u8; 32] {
        let mut all = [0; 32];
        let hex = hex.as_str().unwrap();
        for (place, byte) in all.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[2 * place..2 * place + 2], 16).unwrap();
        }
        all
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[test]
    fn a_login_for_two_sites_is_bound_as_recorded() {
        let all = sample("fixtures/multi-host/secret-deposit-v2.json");
        let mut cases = all["cases"].as_array().unwrap().iter();
        let case = cases.find(|case| case["case"] == "two-origins").unwrap();
        let params = &case["params"];
        let text = |name: &str| params[name].as_str().unwrap().to_owned();
        let origins = params["origins"].as_array().unwrap();
        let deposit = Deposit {
            id: text("deposit_id"),
            member: text("member_id"),
            contents: Contents::Secret {
                name: text("name"),
                scope: Scope::Login {
                    sites: (origins.iter())
                        .map(|one| one.as_str().unwrap().to_owned())
                        .collect(),
                },
            },
        };
        assert_eq!(hex(&deposit.bound_to()), case["aad_hex"].as_str().unwrap());
    }

    /// Keys for a port, for a number, and for several places at once, down to the last byte.
    #[test]
    fn a_key_for_a_port_is_sealed_as_recorded() {
        let all = sample("fixtures/secret-rule-port-vault-v1/deposit.json");
        let keys = &all["keys"];
        let mut sealed_ones = 0;
        for case in all["cases"].as_array().unwrap() {
            let params = &case["request"]["params"];
            // The last one is a request that the vault refuses, and nothing here makes it.
            let Some(bound_to) = case["aad_hex"].as_str() else {
                assert_eq!(case["reply"]["error"], "invalid_params");
                continue;
            };
            let text = |one: &Value, name: &str| one[name].as_str().map(str::to_owned);
            let rule = |one: &Value| Rule {
                host: text(one, "host").unwrap(),
                path: text(one, "path_prefix").unwrap_or_default(),
                port: one["port"].as_u64().map(|port| port.try_into().unwrap()),
            };
            let rules = match params["rules"].as_array() {
                Some(rules) => rules.iter().map(rule).collect(),
                None => vec![rule(params)],
            };
            let deposit = Deposit {
                id: text(params, "deposit_id").unwrap(),
                member: text(params, "member_id").unwrap(),
                contents: Contents::Secret {
                    name: text(params, "name").unwrap(),
                    scope: Scope::Key {
                        rules,
                        place: Place::Header("x-api-key".into()),
                    },
                },
            };
            assert_eq!(hex(&deposit.bound_to()), bound_to);
            let to_seal = deposit.to_seal(bytes(&keys["vault_deposit_public_hex"]));
            let value = Typed::new(b"example-service-key-0001".to_vec());
            let phone = DepositKey::take(&mut bytes(&keys["phone_deposit_private_hex"]));
            let sealed = seal(
                &to_seal,
                Values::Key(value),
                &phone,
                bytes(&case["ephemeral_ikm_hex"]),
            );
            let made = deposit.params(&sealed.unwrap());
            let made: Value = serde_json::from_str(&made).unwrap();
            assert_eq!(made, *params, "{}", case["case"]);
            sealed_ones += 1;
        }
        assert_eq!(sealed_ones, 4);
    }

    /// The key of a service, down to the last byte, with one field and with several.
    #[test]
    fn the_key_of_a_service_is_sealed_as_recorded() {
        for file in ["openai", "appstoreconnect"] {
            let sample = sample(&format!("fixtures/key-deposit-v1/{file}.json"));
            let params = &sample["request"]["params"];
            let text = |name: &str| params[name].as_str().map(str::to_owned);
            let plain: Value =
                serde_json::from_str(sample["plaintext"]["utf8"].as_str().unwrap()).unwrap();
            let fields: Vec<(FieldName, String)> = (plain.as_object().unwrap().iter())
                .map(|(name, value)| {
                    let name = FieldName {
                        name: name.as_str().into(),
                        most: 8_192,
                    };
                    (name, value.as_str().unwrap().to_owned())
                })
                .collect();
            let deposit = Deposit {
                id: text("deposit_id").unwrap(),
                member: text("member_id").unwrap(),
                contents: Contents::Service {
                    provider: text("provider").unwrap(),
                    connect_ref: text("connect_ref"),
                    label: text("label"),
                    fields: fields.iter().map(|(name, _)| name.clone()).collect(),
                },
            };
            assert_eq!(
                deposit.bound_to(),
                sample["aad"]["utf8"].as_str().unwrap().as_bytes()
            );
            let hpke = &sample["hpke"];
            let to_seal = deposit.to_seal(bytes(&hpke["vault"]["pk_hex"]));
            assert_eq!(
                to_seal.info,
                hpke["info"]["utf8"].as_str().unwrap().as_bytes()
            );
            let values = Values::Fields(
                (fields.into_iter())
                    .map(|(name, value)| (name, Typed::new(value.into_bytes())))
                    .collect(),
            );
            let phone = DepositKey::take(&mut bytes(&hpke["phone"]["sk_hex"]));
            let sealed = seal(&to_seal, values, &phone, bytes(&hpke["ikm_e_hex"])).unwrap();
            let made: Value = serde_json::from_str(&deposit.params(&sealed)).unwrap();
            assert_eq!(made, *params, "{file}");
        }
    }
}
