//! The names people give to profiles and folders: 1 to 128 characters on one line, without spaces at the ends.

use lb_profile_schema::profile::{FolderName, ProfileName};

use crate::errors::{ApiResult, invalid};

/// Longest name, characters (the pattern of `ProfileName` and `FolderName`).
const LONGEST: usize = 128;

/// The name of a profile as it is stored; `member` is where the call has it.
pub(crate) fn of_profile(member: &str, name: &ProfileName) -> ApiResult<ProfileName> {
    let rule = "a profile's name has 1 to 128 characters on one line";
    Ok(ProfileName(checked(member, &name.0, rule)?))
}

/// The name of a folder as it is stored.
pub(crate) fn of_folder(member: &str, name: &FolderName) -> ApiResult<FolderName> {
    let rule = "a folder's name has 1 to 128 characters on one line";
    Ok(FolderName(checked(member, &name.0, rule)?))
}

/// `base` and what comes after it, the base cut where both together would be too long.
pub(crate) fn with_ending(base: &str, ending: &str) -> String {
    let room = LONGEST.saturating_sub(ending.chars().count());
    let kept: String = base.chars().take(room).collect();
    format!("{}{ending}", kept.trim_end())
}

fn checked(member: &str, name: &str, rule: &str) -> ApiResult<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > LONGEST || name.contains(['\r', '\n', '\t']) {
        return Err(invalid(member, rule));
    }
    Ok(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_one_line_of_at_most_128_characters() {
        let kept = |name: &str| of_profile("name", &ProfileName(name.into())).map(|name| name.0);
        assert_eq!(kept(" Shop 1 ").ok().as_deref(), Some("Shop 1"));
        assert!(kept(&"\u{44f}".repeat(128)).is_ok());
        for wrong in ["", "  ", "a\nb", "a\tb", &"n".repeat(129)] {
            assert!(kept(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_long_name_gives_way_to_its_ending() {
        assert_eq!(with_ending("Shop", " (2)"), "Shop (2)");
        let cut = with_ending(&"\u{44f}".repeat(128), " (2)");
        assert_eq!(cut.chars().count(), 128);
        assert!(cut.ends_with("\u{44f} (2)"));
    }
}
