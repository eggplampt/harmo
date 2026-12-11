use harmo::offers::config::OfferConfig;
use harmo::offers::settings::{SETTINGS, setting_named};
use std::collections::HashSet;

/// Returns the value a setting reads back after being set to `value` on the default configuration.
fn read_back(name: &str, value: f64) -> f64 {
    let setting = setting_named(name).unwrap();
    let mut config = OfferConfig::default();
    (setting.set)(&mut config, value);
    (setting.get)(&config)
}

#[test]
fn every_setting_reads_back_the_value_it_was_set_to() {
    let differing: Vec<&str> =
        SETTINGS.iter().map(|s| s.name).filter(|name| read_back(name, 1.0) != 1.0).collect();
    assert_eq!(differing, Vec::<&str>::new());
}

#[test]
fn no_two_settings_share_a_name() {
    let names: HashSet<&str> = SETTINGS.iter().map(|s| s.name).collect();
    assert_eq!(names.len(), SETTINGS.len());
}

#[test]
fn a_negative_value_leaves_an_optional_setting_unset() {
    let mut config = OfferConfig::default();
    (setting_named("merged_kin").unwrap().set)(&mut config, -1.0);
    assert_eq!(config.engine.merged_kin, None);
}

#[test]
fn setting_a_margin_changes_the_field_it_names() {
    let mut config = OfferConfig::default();
    (setting_named("offer_margin").unwrap().set)(&mut config, 0.5);
    assert_eq!(config.offer_margin, 0.5);
}
