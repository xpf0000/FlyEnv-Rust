use flyenv_platform::discovery::version_components;

pub(super) const MINIMUM: &str = "5.23.0";
pub(super) const RECOMMENDED_JAVA: u32 = 21;

pub(super) fn java_majors(version: &str) -> &'static [u32] {
    let Some(parts) = version_components(version) else {
        return &[];
    };
    let calendar = version
        .split_once('.')
        .filter(|(year, rest)| {
            year.len() == 4
                && rest
                    .split_once('.')
                    .is_some_and(|(month, _)| month.len() == 2)
        })
        .is_some();
    match parts.as_slice() {
        [year, month, _] if calendar && (*year > 2025 || (*year == 2025 && *month >= 10)) => {
            &[21, 25]
        }
        [2025, 1..=9, _] if calendar => &[21],
        [major, minor, _] if (*major, *minor) >= (5, 23) => &[17, 21],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn honors_the_original_java_transitions() {
        for (version, expected) in [
            ("5.22.9", [].as_slice()),
            ("5.23.0", &[17, 21]),
            ("5.26.35", &[17, 21]),
            ("2025.01.0", &[21]),
            ("2025.09.3", &[21]),
            ("2025.10.0", &[21, 25]),
            ("2026.01.0", &[21, 25]),
            ("2026.01.0-preview", &[]),
        ] {
            assert_eq!(java_majors(version), expected, "{version}");
        }
    }
}
