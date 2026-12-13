//! Lokyr's identity, a release's or a development's, which the build
//! chooses: a release's of `LOKYR_IDENTITY=release`, which the releases'
//! builds set, and a development's of every other build, so that a build
//! of the code checked out never reads nor writes the installed app's
//! config, state, installed plugins, log or preferences, and never takes
//! its bundle's identifier.

/// The variable that names the identity as the binaries build:
/// [`Identity::RELEASE_VALUE`] for a release's.
pub const VARIABLE: &str = "LOKYR_IDENTITY";

/// A release's identity or a development's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Identity {
    /// The releases', of the installed app: its places and its bundle's
    /// identifier as they have always been.
    Release,
    /// Every other build's: tests, `cargo run`, a bundle of the code
    /// checked out, of places and an identifier of their own.
    Development,
}

impl Identity {
    /// The value of [`VARIABLE`] that names a release's identity.
    pub const RELEASE_VALUE: &str = "release";

    /// The identity of this build, as [`VARIABLE`] named it when it built.
    pub fn of_build() -> Self {
        Self::of_value(option_env!("LOKYR_IDENTITY"))
    }

    /// The identity that `value`, [`VARIABLE`]'s, names: a release's of
    /// [`Identity::RELEASE_VALUE`] alone.
    pub fn of_value(value: Option<&str>) -> Self {
        if value == Some(Self::RELEASE_VALUE) {
            Self::Release
        } else {
            Self::Development
        }
    }

    /// The name of its folders, of the config, the data, the cache and the
    /// log elsewhere than macOS, in whichever base folder.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Release => "lokyr",
            Self::Development => "lokyr-dev",
        }
    }

    /// Its bundle's identifier on macOS, which the system keeps its
    /// preferences, notifications, permissions and registrations by.
    pub fn bundle_identifier(self) -> &'static str {
        match self {
            Self::Release => "io.github.sephiroth74.lokyr",
            Self::Development => "io.github.sephiroth74.lokyr.dev",
        }
    }

    /// Its name in the menu bar, the Dock and the Finder, and its log's
    /// folder's in `~/Library/Logs` on macOS.
    pub fn name(self) -> &'static str {
        match self {
            Self::Release => "Lokyr",
            Self::Development => "Lokyr Dev",
        }
    }

    /// The name of the command line tool `tool`'s link, as Install Command
    /// Line Tools makes it: `lokyr` and `sleip` of a release, `lokyr-dev`
    /// and `sleip-dev` of a development.
    pub fn tool_link(self, tool: &str) -> String {
        match self {
            Self::Release => tool.to_owned(),
            Self::Development => format!("{tool}-dev"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_s_identity_is_named_by_its_value_alone() {
        assert_eq!(Identity::of_value(Some("release")), Identity::Release);
        for value in [
            None,
            Some(""),
            Some("Release"),
            Some("dev"),
            Some("releases"),
        ] {
            assert_eq!(
                Identity::of_value(value),
                Identity::Development,
                "{value:?}"
            );
        }
    }

    #[test]
    fn a_test_s_build_is_a_development_s() {
        // The workspace's tests build of no variable, as `cargo test` does.
        if option_env!("LOKYR_IDENTITY").is_none() {
            assert_eq!(Identity::of_build(), Identity::Development);
        }
    }

    #[test]
    fn the_two_identities_share_no_place_nor_identifier() {
        let (release, development) = (Identity::Release, Identity::Development);
        assert_eq!(
            (
                release.folder(),
                release.bundle_identifier(),
                release.name()
            ),
            ("lokyr", "io.github.sephiroth74.lokyr", "Lokyr")
        );
        assert_eq!(
            (
                development.folder(),
                development.bundle_identifier(),
                development.name()
            ),
            ("lokyr-dev", "io.github.sephiroth74.lokyr.dev", "Lokyr Dev")
        );
        assert_eq!(
            (release.tool_link("sleip"), development.tool_link("sleip")),
            ("sleip".to_owned(), "sleip-dev".to_owned())
        );
    }
}
