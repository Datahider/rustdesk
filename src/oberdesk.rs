use std::collections::HashMap;

struct BuildProfile {
    app_name: &'static str,
    rendezvous_server: &'static str,
    server_key: &'static str,
    hard_settings: HashMap<&'static str, &'static str>,
}

fn quick_support_profile() -> BuildProfile {
    BuildProfile {
        app_name: "Oberdesk QuickSupport",
        rendezvous_server: "91.189.84.11",
        server_key: "gXVYC9jCgYeX4nbRlw31WueEBBnYyYfXMMGMsGcTb7E=",
        hard_settings: HashMap::from([
            ("conn-type", "incoming"),
            ("disable-settings", "Y"),
            ("disable-ab", "Y"),
            ("disable-account", "Y"),
            ("disable-installation", "Y"),
        ]),
    }
}

#[cfg(feature = "oberdesk-quicksupport")]
pub(crate) fn apply_build_profile() {
    use hbb_common::config;

    let profile = quick_support_profile();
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

#[cfg(not(feature = "oberdesk-quicksupport"))]
pub(crate) fn apply_build_profile() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_support_profile_matches_documented_contract() {
        let profile = quick_support_profile();

        assert_eq!(profile.app_name, "Oberdesk QuickSupport");
        assert_eq!(profile.rendezvous_server, "91.189.84.11");
        assert_eq!(
            profile.server_key,
            "gXVYC9jCgYeX4nbRlw31WueEBBnYyYfXMMGMsGcTb7E="
        );
        assert_eq!(profile.hard_settings.get("conn-type"), Some(&"incoming"));
        assert_eq!(profile.hard_settings.get("disable-settings"), Some(&"Y"));
        assert_eq!(profile.hard_settings.get("disable-ab"), Some(&"Y"));
        assert_eq!(profile.hard_settings.get("disable-account"), Some(&"Y"));
        assert_eq!(
            profile.hard_settings.get("disable-installation"),
            Some(&"Y")
        );
    }
}
