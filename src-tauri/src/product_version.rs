pub fn from_config(config: Option<&str>, cargo_version: &str) -> String {
    let Some(config) = config else {
        return cargo_version.to_string();
    };
    serde_json::from_str::<serde_json::Value>(config)
        .expect("TAURI_CONFIG must be valid JSON")
        .get("version")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| cargo_version.to_string())
}

#[cfg(test)]
mod tests {
    use super::from_config;

    #[test]
    fn tauri_version_override_is_the_compiled_product_version() {
        assert_eq!(
            from_config(Some(r#"{"version":"1.0.1"}"#), "1.0.1+4"),
            "1.0.1"
        );
    }

    #[test]
    fn candidate_tauri_version_keeps_its_revision() {
        assert_eq!(
            from_config(Some(r#"{"version":"1.0.1+4"}"#), "1.0.1+4"),
            "1.0.1+4"
        );
    }

    #[test]
    fn ordinary_cargo_build_uses_the_package_version() {
        assert_eq!(from_config(None, "1.0.1+4"), "1.0.1+4");
    }
}
