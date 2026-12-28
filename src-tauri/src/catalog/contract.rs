//! The launcher contract of an engine version: the number of what the launcher relies on from it
//! (`docs/engine-contract.md`, The contract number).

/// The highest contract this launcher knows. Raise it with the code and the page that follow the new one.
pub const SUPPORTED: u32 = 1;

/// The contract of a release whose assets are `names`, from the asset `launcher-contract-<n>.txt`. The versions
/// published before that asset follow the first one. A number that cannot be read is one this launcher does not know.
#[must_use]
pub fn of_assets<'a>(names: impl IntoIterator<Item = &'a str>) -> u32 {
    names
        .into_iter()
        .filter_map(|name| name.strip_prefix("launcher-contract-")?.strip_suffix(".txt"))
        .map(|number| number.parse().unwrap_or(u32::MAX))
        .max()
        .unwrap_or(1)
}

/// What to tell the user of an engine that follows `contract`; `None` when this launcher knows it.
#[must_use]
pub fn needs_newer_launcher(contract: u32) -> Option<String> {
    (contract > SUPPORTED)
        .then(|| "This version needs a newer launcher. Look for an update in Settings, then install it.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_without_the_asset_follows_the_first_contract() {
        assert_eq!(of_assets(["aylo-engine-0.2.2-macos-arm64.zip", "SHA256SUMS"]), 1);
        assert_eq!(of_assets([]), 1);
    }

    #[test]
    fn reads_the_number_in_the_name() {
        assert_eq!(of_assets(["SHA256SUMS", "launcher-contract-1.txt"]), 1);
        assert_eq!(of_assets(["launcher-contract-12.txt"]), 12);
    }

    #[test]
    fn a_number_that_cannot_be_read_is_not_known() {
        for name in ["launcher-contract-x.txt", "launcher-contract-99999999999.txt"] {
            assert!(needs_newer_launcher(of_assets([name])).is_some(), "{name}");
        }
    }

    #[test]
    fn only_a_higher_contract_needs_a_newer_launcher() {
        assert_eq!(needs_newer_launcher(SUPPORTED), None);
        assert!(needs_newer_launcher(SUPPORTED + 1).unwrap().contains("newer launcher"));
    }
}
