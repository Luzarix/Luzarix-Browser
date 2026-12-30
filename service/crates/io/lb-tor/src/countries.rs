//! The countries with exits as the program brought them: shown until the client has fetched a list of its own.

use lb_api::methods::tor::countries::TorCountryList;
use lb_profile_schema::Timestamp;

/// Written down by the client itself on the day it names.
const BROUGHT: &str = include_str!("../data/exits.json");

pub(crate) fn brought() -> TorCountryList {
    serde_json::from_str(BROUGHT).unwrap_or_else(|_| TorCountryList {
        as_of: Timestamp(time::OffsetDateTime::UNIX_EPOCH),
        countries: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_list_that_comes_with_the_program_is_readable() {
        let list = super::brought();
        assert!(!list.countries.is_empty());
        let falling = list
            .countries
            .is_sorted_by(|one, two| one.exits >= two.exits);
        assert!(falling, "the countries with the most exits come first");
    }
}
