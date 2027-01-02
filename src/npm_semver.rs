use semver::{Version, VersionReq};

#[derive(Debug, PartialEq)]
pub enum RangeResult {
    Matches,
    DoesNotMatch,
    Unsupported(String),
}

fn normalize_version(input: &str) -> Result<Version, String> {
    let input = input.trim().trim_start_matches('v');
    Version::parse(input).map_err(|error| error.to_string())
}

fn parse_alternative(alternative: &str) -> Result<VersionReq, String> {
    let normalized = alternative.replace(',', " ");
    let tokens: Vec<&str> = normalized.split_whitespace().collect();

    if tokens.is_empty() {
        return Err("Empty range alternative".to_string());
    }

    let mut requirements = Vec::new();
    let mut index = 0;

    while index < tokens.len() {
        let token = tokens[index];

        let (operator, value) = if matches!(token, ">=" | "<=" | ">" | "<" | "=" | "^" | "~") {
            index += 1;

            if index >= tokens.len() {
                return Err(format!("Missing version after {token}"));
            }

            (token, tokens[index])
        } else {
            let operator = [">=", "<=", ">", "<", "=", "^", "~"]
                .iter()
                .find(|operator| token.starts_with(**operator))
                .copied();

            match operator {
                Some(operator) => (operator, &token[operator.len()..]),
                None => ("=", token),
            }
        };

        if value.is_empty() {
            return Err(format!("Missing version in range token: {token}"));
        }

        // npm fills omitted components with zeros for these lower/upper bounds.
        let padded;
        let value = if matches!(operator, ">=" | "<")
            && value
                .split('.')
                .all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
        {
            padded = match value.matches('.').count() {
                0 => format!("{value}.0.0"),
                1 => format!("{value}.0"),
                _ => value.to_owned(),
            };
            &padded
        } else {
            value
        };
        let version =
            normalize_version(value).map_err(|_| format!("Unsupported range token: {token}"))?;

        requirements.push(format!("{operator}{version}"));
        index += 1;
    }

    VersionReq::parse(&requirements.join(", ")).map_err(|error| error.to_string())
}

pub fn satisfies(version: &str, range: &str) -> RangeResult {
    let version = match normalize_version(version) {
        Ok(version) => version,
        Err(error) => return RangeResult::Unsupported(error),
    };

    let range = range.trim();

    if range.is_empty() || range == "*" || range.eq_ignore_ascii_case("x") {
        return RangeResult::Matches;
    }

    let alternatives: Vec<&str> = range.split("||").collect();

    for alternative in alternatives {
        let alternative = alternative.trim();

        if alternative.is_empty() {
            return RangeResult::Unsupported("Empty range alternative".to_string());
        }

        let requirement = match parse_alternative(alternative) {
            Ok(requirement) => requirement,
            Err(error) => return RangeResult::Unsupported(error),
        };

        if requirement.matches(&version) {
            return RangeResult::Matches;
        }
    }

    RangeResult::DoesNotMatch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_engine_bounds() {
        assert_eq!(satisfies("v20.5.1", ">=18 <21"), RangeResult::Matches);
        assert_eq!(satisfies("18.1.0", ">=18.2"), RangeResult::DoesNotMatch);
    }

    #[test]
    fn matches_caret_range() {
        assert_eq!(satisfies("18.2.0", "^18.0.0"), RangeResult::Matches);
    }

    #[test]
    fn rejects_incompatible_caret_range() {
        assert_eq!(satisfies("19.0.0", "^18.0.0"), RangeResult::DoesNotMatch);
    }

    #[test]
    fn matches_tilde_range() {
        assert_eq!(satisfies("18.2.5", "~18.2.0"), RangeResult::Matches);
    }

    #[test]
    fn matches_exact_version() {
        assert_eq!(satisfies("18.2.0", "18.2.0"), RangeResult::Matches);
    }

    #[test]
    fn supports_or_ranges() {
        assert_eq!(
            satisfies("19.1.0", "^18.0.0 || ^19.0.0"),
            RangeResult::Matches
        );
    }

    #[test]
    fn supports_compound_comparators() {
        assert_eq!(
            satisfies("18.5.0", ">=18.0.0 <19.0.0"),
            RangeResult::Matches
        );
    }

    #[test]
    fn rejects_version_outside_compound_range() {
        assert_eq!(
            satisfies("19.0.0", ">=18.0.0 <19.0.0"),
            RangeResult::DoesNotMatch
        );
    }

    #[test]
    fn supports_spaced_comparators() {
        assert_eq!(
            satisfies("18.5.0", ">= 18.0.0 < 19.0.0"),
            RangeResult::Matches
        );
    }

    #[test]
    fn supports_comma_separated_comparators() {
        assert_eq!(
            satisfies("18.5.0", ">=18.0.0, <19.0.0"),
            RangeResult::Matches
        );
    }

    #[test]
    fn supports_universal_range() {
        assert_eq!(satisfies("18.2.0", "*"), RangeResult::Matches);
    }

    #[test]
    fn rejects_unsupported_wildcard_range() {
        assert!(matches!(
            satisfies("18.2.0", "18.x"),
            RangeResult::Unsupported(_)
        ));
    }

    #[test]
    fn rejects_invalid_version() {
        assert!(matches!(
            satisfies("not-a-version", "^18.0.0"),
            RangeResult::Unsupported(_)
        ));
    }

    #[test]
    fn rejects_missing_comparator_version() {
        assert!(matches!(
            satisfies("18.2.0", ">= "),
            RangeResult::Unsupported(_)
        ));
    }
}
