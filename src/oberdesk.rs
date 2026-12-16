use std::collections::HashMap;

struct BuildProfile {
    app_name: &'static str,
    rendezvous_server: &'static str,
    server_key: &'static str,
    hard_settings: HashMap<&'static str, &'static str>,
}

fn oberdesk_profile() -> BuildProfile {
    BuildProfile {
        app_name: "Oberdesk Remote",
        rendezvous_server: "91.189.84.11",
        server_key: "gXVYC9jCgYeX4nbRlw31WueEBBnYyYfXMMGMsGcTb7E=",
        hard_settings: HashMap::new(),
    }
}

#[cfg(feature = "oberdesk")]
pub(crate) fn apply_build_profile() {
    use hbb_common::config;

    let profile = oberdesk_profile();
    *config::APP_NAME.write().unwrap() = profile.app_name.to_owned();
    *config::PROD_RENDEZVOUS_SERVER.write().unwrap() = profile.rendezvous_server.to_owned();
    config::OVERWRITE_SETTINGS
        .write()
        .unwrap()
        .insert("key".to_owned(), profile.server_key.to_owned());

    let mut hard_settings = config::HARD_SETTINGS.write().unwrap();
    hard_settings.extend(
        profile
            .hard_settings
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned())),
    );
}

#[cfg(not(feature = "oberdesk"))]
pub(crate) fn apply_build_profile() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oberdesk_profile_matches_documented_contract() {
        let profile = oberdesk_profile();

        assert_eq!(profile.app_name, "Oberdesk Remote");
        assert_eq!(profile.rendezvous_server, "91.189.84.11");
        assert_eq!(
            profile.server_key,
            "gXVYC9jCgYeX4nbRlw31WueEBBnYyYfXMMGMsGcTb7E="
        );
        assert!(profile.hard_settings.is_empty());
    }
}
