use k_switch_lib::identity;
use k_switch_lib::{get_app_config_dir, get_claude_settings_path, parse_deeplink_url, Database};
use serial_test::serial;

#[test]
fn k_switch_runtime_namespaces_are_independent_from_upstream() {
    assert_eq!(identity::PRODUCT_NAME, "K Switch");
    assert_eq!(identity::APP_CONFIG_DIR_NAME, ".k-switch");
    assert_eq!(identity::DATABASE_FILENAME, "k-switch.db");
    assert_eq!(identity::DEEP_LINK_SCHEME, "k-switch");
    assert_eq!(identity::DEFAULT_WEBDAV_ROOT, "k-switch-sync");
    assert_eq!(
        identity::CODEX_MODEL_CATALOG_FILENAME,
        "k-switch-model-catalog.json"
    );
    assert_eq!(identity::LOG_FILE_STEM, "k-switch");
    assert_eq!(identity::TRAY_ID, "k-switch");
    assert_eq!(identity::THEME_STORAGE_KEY, "k-switch-theme");
    // ADR 0007 例外保留项
    assert_eq!(identity::DEFAULT_PROXY_PORT, 15731);
    assert_eq!(
        identity::CLAUDE_DESKTOP_PROFILE_ID,
        "00000000-0000-4000-8000-000000157310"
    );
}

#[test]
#[serial]
fn k_switch_private_data_is_separate_while_harness_paths_stay_shared() {
    let home = tempfile::tempdir().expect("temp home");
    std::env::set_var("CC_SWITCH_TEST_HOME", home.path());

    assert_eq!(
        get_app_config_dir(),
        home.path().join(identity::APP_CONFIG_DIR_NAME)
    );
    assert_eq!(
        get_claude_settings_path(),
        home.path().join(".claude").join("settings.json")
    );

    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[test]
#[serial]
fn database_initialization_creates_only_the_k_switch_database() {
    let home = tempfile::tempdir().expect("temp home");
    std::env::set_var("CC_SWITCH_TEST_HOME", home.path());

    let database = Database::init().expect("initialize K Switch database");
    drop(database);

    assert!(home
        .path()
        .join(identity::APP_CONFIG_DIR_NAME)
        .join(identity::DATABASE_FILENAME)
        .is_file());
    assert!(!home.path().join(".cc-switch/cc-switch.db").exists());

    std::env::remove_var("CC_SWITCH_TEST_HOME");
}

#[tokio::test]
async fn new_proxy_configuration_uses_the_k_switch_port() {
    let database = Database::memory().expect("in-memory database");

    let config = database
        .get_proxy_config()
        .await
        .expect("default proxy configuration");

    assert_eq!(config.listen_port, identity::DEFAULT_PROXY_PORT);
}

#[test]
fn deep_links_use_only_the_k_switch_scheme() {
    let k_switch_url = "k-switch://v1/import?resource=provider&app=claude&name=KSwitch";
    assert!(parse_deeplink_url(k_switch_url).is_ok());

    let upstream_url = "ccswitch://v1/import?resource=provider&app=claude&name=Upstream";
    assert!(parse_deeplink_url(upstream_url).is_err());

    // 更名前的旧 scheme 不再接受（未发布，无存量链接负担）
    let legacy_url = "ccswitch-lite://v1/import?resource=provider&app=claude&name=Legacy";
    assert!(parse_deeplink_url(legacy_url).is_err());
}

#[test]
fn master_icon_matches_approved_brand_asset() {
    use image::{GenericImageView, ImageReader};

    let icon_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icons/icon.png");
    let image = ImageReader::open(icon_path)
        .expect("open master icon")
        .decode()
        .expect("decode master icon");

    assert_eq!(image.dimensions(), (512, 512));
    // 125 Kaiserreich: 红色主导区域(两处徽章红)保持 red-dominant。
    for (x, y) in [(195, 100), (168, 420)] {
        let [red, green, blue, alpha] = image.get_pixel(x, y).0;
        assert!(alpha > 240);
        assert!(red > green + 40 && red > blue + 40);
    }
    // 黑白红三色: 近白冠顶与纯黑底部
    let white = image.get_pixel(300, 120).0;
    assert!(white[0] > 200 && white[1] > 200 && white[2] > 200);
    let black = image.get_pixel(390, 150).0;
    assert!(black[0] < 40 && black[1] < 40 && black[2] < 40);
    assert_eq!(image.get_pixel(0, 0).0[3], 0);
}
