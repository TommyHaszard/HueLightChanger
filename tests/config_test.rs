use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_parse_config_with_inline_token() {
    let config_content = r#"
[homeassistant]
url = "http://192.168.1.100:8123"
token = "test_token_123"
"#;

    let mut file = NamedTempFile::new().unwrap();
    file.write_all(config_content.as_bytes()).unwrap();

    let config = light_changer::config::Config::from_file(file.path()).unwrap();

    assert_eq!(config.homeassistant.url, "http://192.168.1.100:8123");
    assert_eq!(config.get_token().unwrap(), "test_token_123");
}

#[test]
fn test_token_from_file() {
    let mut token_file = NamedTempFile::new().unwrap();
    token_file.write_all(b"secret_token_from_file\n").unwrap();

    let config_content = format!(
        r#"
[homeassistant]
url = "http://localhost:8123"
token_file = "{}"
"#,
        token_file.path().display()
    );

    let mut config_file = NamedTempFile::new().unwrap();
    config_file.write_all(config_content.as_bytes()).unwrap();

    let config = light_changer::config::Config::from_file(config_file.path()).unwrap();
    assert_eq!(config.get_token().unwrap(), "secret_token_from_file");
}

#[test]
fn test_token_from_command() {
    let config_content = r#"
[homeassistant]
url = "http://localhost:8123"
token_command = "echo command_token"
"#;

    let mut file = NamedTempFile::new().unwrap();
    file.write_all(config_content.as_bytes()).unwrap();

    let config = light_changer::config::Config::from_file(file.path()).unwrap();
    assert_eq!(config.get_token().unwrap(), "command_token");
}

#[test]
fn test_token_priority_command_over_file() {
    let mut token_file = NamedTempFile::new().unwrap();
    token_file.write_all(b"file_token").unwrap();

    let config_content = format!(
        r#"
[homeassistant]
url = "http://localhost:8123"
token_command = "echo command_wins"
token_file = "{}"
token = "inline_token"
"#,
        token_file.path().display()
    );

    let mut config_file = NamedTempFile::new().unwrap();
    config_file.write_all(config_content.as_bytes()).unwrap();

    let config = light_changer::config::Config::from_file(config_file.path()).unwrap();
    assert_eq!(config.get_token().unwrap(), "command_wins");
}
