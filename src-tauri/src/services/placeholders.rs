use crate::error::AppError;

const SIMPLE_PLACEHOLDERS: &[&str] = &["path", "name", "branch", "remote", "id"];

pub fn is_valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() || first.is_ascii_digit() => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '_')
}

pub fn is_valid_url_key(key: &str) -> bool {
    is_valid_key(key)
}

fn placeholders_in(argument: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut rest = argument;

    while let Some(open) = rest.find('{') {
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('}') else {
            break;
        };
        let content = &after_open[..close];
        let looks_like_placeholder = !content.is_empty()
            && content
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | ':'));

        if looks_like_placeholder {
            result.push(content.to_string());
        }
        rest = &after_open[close + 1..];
    }

    result
}

pub fn validate_argv(argv: &[String]) -> Result<(), AppError> {
    for argument in argv {
        for placeholder in placeholders_in(argument) {
            if SIMPLE_PLACEHOLDERS.contains(&placeholder.as_str()) {
                continue;
            }
            if let Some(key) = placeholder.strip_prefix("url:") {
                if is_valid_url_key(key) {
                    continue;
                }
            }
            return Err(AppError::msg(format!(
                "Placeholder descoñecido na acción: {{{placeholder}}}"
            )));
        }
    }
    Ok(())
}

pub fn required_url_keys(argv: &[String]) -> Vec<String> {
    let mut keys = Vec::new();
    for argument in argv {
        for placeholder in placeholders_in(argument) {
            if let Some(key) = placeholder.strip_prefix("url:") {
                if is_valid_url_key(key) && !keys.iter().any(|existing| existing == key) {
                    keys.push(key.to_string());
                }
            }
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_required_url_keys_in_order_without_duplicates() {
        let argv = vec![
            "xdg-open".to_string(),
            "{url:remote}".to_string(),
            "{url:local}/{url:remote}".to_string(),
            "{path}".to_string(),
        ];

        assert_eq!(required_url_keys(&argv), vec!["remote", "local"]);
    }

    #[test]
    fn accepts_known_placeholders_and_rejects_unknown_ones() {
        let valid = vec![
            "{path}".to_string(),
            "{url:remote}".to_string(),
            "{name}".to_string(),
        ];
        assert!(validate_argv(&valid).is_ok());

        let invalid = vec!["{desconocido}".to_string()];
        assert!(validate_argv(&invalid).is_err());
    }

    #[test]
    fn ignores_braces_that_are_not_placeholders() {
        let argv = vec!["{\"a\":1}".to_string()];
        assert!(validate_argv(&argv).is_ok());
        assert!(required_url_keys(&argv).is_empty());
    }
}
