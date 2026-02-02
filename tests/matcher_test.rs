use light_changer::matcher::TargetMatcher;
use light_changer::types::Light;
use std::collections::HashMap;

fn sample_lights() -> Vec<Light> {
    vec![
        Light {
            entity_id: "light.kitchen".to_string(),
            name: "Kitchen".to_string(),
            state: "on".to_string(),
            brightness: Some(75),
            color_temp: None,
            rgb: None,
            available: None,
        },
        Light {
            entity_id: "light.bedroom_ceiling".to_string(),
            name: "Bedroom Ceiling".to_string(),
            state: "off".to_string(),
            brightness: None,
            color_temp: None,
            rgb: None,
            available: None,
        },
    ]
}

#[test]
fn test_match_by_entity_id() {
    let matcher = TargetMatcher::new(sample_lights(), HashMap::new());
    let result = matcher.resolve("light.kitchen").unwrap();
    assert_eq!(result, "light.kitchen");
}

#[test]
fn test_match_by_name_case_insensitive() {
    let matcher = TargetMatcher::new(sample_lights(), HashMap::new());
    let result = matcher.resolve("kitchen").unwrap();
    assert_eq!(result, "light.kitchen");
}

#[test]
fn test_match_by_alias() {
    let mut aliases = HashMap::new();
    aliases.insert("k".to_string(), "light.kitchen".to_string());
    let matcher = TargetMatcher::new(sample_lights(), aliases);
    let result = matcher.resolve("k").unwrap();
    assert_eq!(result, "light.kitchen");
}
