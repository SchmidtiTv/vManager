use super::*;

#[test]
fn explicit_path_wins_over_platform_default() {
    let explicit = Path::new("/etc/vmanager/custom.toml");
    assert_eq!(
        Config::resolve_path(Some(explicit)).unwrap(),
        PathBuf::from("/etc/vmanager/custom.toml")
    );
}

#[test]
fn default_path_lives_in_the_config_dir() {
    let path = Config::resolve_path(None).unwrap();

    // The layout below the config dir is platform-specific; assert only on shared parts.
    assert_eq!(path.file_name().unwrap(), "config.toml", "got {path:?}");
    assert!(
        path.components().any(|part| part.as_os_str() == "vmanager"),
        "config path should sit under a vmanager directory, got {path:?}"
    );
}

#[test]
fn missing_file_yields_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("absent.toml");

    let (config, reported) = Config::load(Some(&path)).unwrap();
    assert_eq!(config, Config::default());
    assert_eq!(reported, path);
}

#[test]
fn a_hand_written_file_is_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        "data_dir = '/srv/vmanager'\nkeep_versions = 4\ncompression_level = 9\n",
    )
    .unwrap();

    let (loaded, _) = Config::load(Some(&path)).unwrap();
    assert_eq!(loaded.data_dir, Some(PathBuf::from("/srv/vmanager")));
    assert_eq!(loaded.keep_versions().unwrap(), 4);
    assert_eq!(loaded.compression_level().unwrap(), 9);
    // Keys the file left out keep their defaults.
    assert_eq!(loaded.compression_threads().unwrap(), 1);
}

#[test]
fn database_defaults_to_a_file_inside_the_data_dir() {
    let config = Config {
        data_dir: Some(PathBuf::from("/srv/vmanager")),
        database: None,
        ..Config::default()
    };
    assert_eq!(
        config.database_path().unwrap(),
        PathBuf::from("/srv/vmanager/vmanager.db")
    );

    let explicit = Config {
        data_dir: Some(PathBuf::from("/srv/vmanager")),
        database: Some(PathBuf::from("/elsewhere/db.sqlite")),
        ..Config::default()
    };
    assert_eq!(
        explicit.database_path().unwrap(),
        PathBuf::from("/elsewhere/db.sqlite")
    );
}

#[test]
fn keep_versions_defaults_and_rejects_zero() {
    assert_eq!(
        Config::default().keep_versions().unwrap(),
        DEFAULT_KEEP_VERSIONS
    );

    let explicit = Config {
        keep_versions: Some(4),
        ..Config::default()
    };
    assert_eq!(explicit.keep_versions().unwrap(), 4);

    // Zero would archive every copy; complain rather than guess.
    let zero = Config {
        keep_versions: Some(0),
        ..Config::default()
    };
    let err = zero.keep_versions().unwrap_err();
    assert!(err.to_string().contains("at least 1"), "{err}");
}

#[test]
fn compression_settings_are_validated() {
    let too_high = Config {
        compression_level: Some(crate::archive::MAX_LEVEL + 1),
        ..Config::default()
    };
    assert!(too_high.compression_level().is_err());

    let no_threads = Config {
        compression_threads: Some(0),
        ..Config::default()
    };
    assert!(no_threads.compression_threads().is_err());

    let valid = Config {
        compression_level: Some(0),
        compression_threads: Some(8),
        ..Config::default()
    };
    assert_eq!(valid.compression_level().unwrap(), 0);
    assert_eq!(valid.compression_threads().unwrap(), 8);
}

#[test]
fn unknown_keys_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "dta_dir = \"/typo\"\n").unwrap();

    let err = Config::load(Some(&path)).unwrap_err();
    assert!(matches!(err, Error::ConfigParse { .. }));
}
