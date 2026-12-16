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
