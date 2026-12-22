const ACTING_WORDS: &[&str] = &[
    "logout",
    "log-out",
    "log_out",
    "logoff",
    "signout",
    "sign-out",
    "sign_out",
    "signoff",
    "login",
    "signin",
    "sign-in",
    "auth",
    "token",
    "nonce",
    "csrf",
    "delete",
    "remove",
    "cancel",
    "confirm",
    "approve",
    "accept",
    "reject",
    "revoke",
    "subscribe",
    "vote",
    "cart",
    "checkout",
    "order",
    "buy",
    "pay",
    "download",
    "export",
    "action=",
    "mode=",
    "cmd=",
    "do=",
];
const ACTING_LINKS: &str = "[download],[onclick],[rel~='nofollow'i],[role='button'i],[ping],\
[data-method],[data-turbo-method],[data-remote],[data-confirm]";

fn rule(eagerness: &str) -> String {
    let words: String = ACTING_WORDS
        .iter()
        .map(|word| format!("[href*='{word}'i],"))
        .collect();
    format!(
        concat!(
            r#"[{{"source":"document","where":{{"and":[{{"href_matches":"/*"}},"#,
            r#"{{"not":{{"selector_matches":"{}{}"}}}}]}},"eagerness":"{}"}}]"#
        ),
        words, ACTING_LINKS, eagerness
    )
}

fn feature_value(json: &str) -> String {
    json.chars()
        .map(|ch| match ch {
            '%' | ',' | ':' | '/' | '<' | '"' | '\\' | '{' | '}' => format!("%{:02X}", ch as u32),
            _ => ch.to_string(),
        })
        .collect()
}

pub(super) fn feature() -> String {
    let rules = format!(
        r#"{{"prefetch":{},"prerender":{}}}"#,
        rule("eager"),
        rule("moderate")
    );
    let config = format!(
        r#"{{"url_match_pattern_to_speculation_rules":{{"*":"{}"}}}}"#,
        rules.replace('"', r#"\""#)
    );
    format!("AutoSpeculationRules:config/{}", feature_value(&config))
}

#[cfg(test)]
mod tests {
    use super::super::LaunchOptions;
    use super::*;

    fn decoded(value: &str) -> String {
        let mut parts = value.split('%');
        let mut text = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            text.push(char::from(u8::from_str_radix(&part[..2], 16).unwrap()));
            text.push_str(&part[2..]);
        }
        text
    }

    #[test]
    fn links_on_the_same_site_load_early_but_never_the_ones_that_act() {
        let feature = feature();
        let config = feature
            .strip_prefix("AutoSpeculationRules:config/")
            .unwrap();
        assert!(
            !config.contains([' ', ',', ':', '/', '<', '"']),
            "Chromium splits on these and leaves an escaped space escaped: {config}"
        );
        let config: serde_json::Value = serde_json::from_str(&decoded(config)).unwrap();
        let rules = config["url_match_pattern_to_speculation_rules"]["*"]
            .as_str()
            .unwrap();
        let rules: serde_json::Value = serde_json::from_str(rules).unwrap();
        for (kind, eagerness) in [("prefetch", "eager"), ("prerender", "moderate")] {
            let rule = &rules[kind][0];
            assert_eq!(rule["eagerness"], eagerness);
            assert_eq!(rule["where"]["and"][0]["href_matches"], "/*");
            let acting = rule["where"]["and"][1]["not"]["selector_matches"]
                .as_str()
                .unwrap();
            for link in ["logout", "delete", "vote", "nonce", "cart"] {
                assert!(
                    acting.contains(&format!("[href*='{link}'i]")),
                    "{kind} {link}"
                );
            }
            assert!(!acting.contains(' '), "{acting}");
        }
    }

    #[test]
    fn every_launch_carries_the_rules_and_a_switch_can_turn_them_off() {
        let named = |args: &[String], list: &str| {
            args.iter()
                .any(|arg| arg.starts_with(list) && arg.contains("AutoSpeculationRules"))
        };
        let mut options = LaunchOptions::new("/tmp/x");
        assert!(named(&options.to_args(), "--enable-features="));
        options.extra_switches = vec!["--disable-features=AutoSpeculationRules".into()];
        assert!(named(&options.to_args(), "--disable-features="));
        assert!(!named(&options.to_args(), "--enable-features="));
    }
}
