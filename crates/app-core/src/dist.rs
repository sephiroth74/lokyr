//! The first-party plugins of the app's distributions, which `cargo xtask
//! gen-dist` writes of `dist/*.toml`: each distribution is a feature of
//! the crate, `dist-<name>`, of a feature of each of its plugins,
//! `plugin-<name>`; a build of several takes the plugins of each.

use lokyr_kernel::plugins::Registration;

/// The registrations of the build's plugins, in the order of their
/// distributions' files, which the app adds and activates in it.
pub(crate) fn plugins() -> Vec<Registration> {
    vec![
        #[cfg(all(feature = "plugin-keymap-macos", target_os = "macos"))]
        lokyr_keymap_macos::registration(),
        #[cfg(feature = "plugin-core-actions")]
        lokyr_core_actions::registration(),
        #[cfg(feature = "plugin-links")]
        lokyr_links::registration(),
        #[cfg(feature = "plugin-tabs")]
        lokyr_tabs::registration(),
        #[cfg(feature = "plugin-splits")]
        lokyr_splits::registration(),
        #[cfg(feature = "plugin-search")]
        lokyr_search_plugin::registration(),
        #[cfg(feature = "plugin-command-palette")]
        lokyr_command_palette::registration(),
        #[cfg(feature = "plugin-quick-terminal")]
        lokyr_quick_terminal::registration(),
        #[cfg(feature = "plugin-progress")]
        lokyr_progress::registration(),
        #[cfg(feature = "plugin-command-header")]
        lokyr_command_header::registration(),
        #[cfg(feature = "plugin-blocks")]
        lokyr_blocks::registration(),
        #[cfg(feature = "plugin-copy-mode")]
        lokyr_copy_mode::registration(),
        #[cfg(feature = "plugin-suggestions")]
        lokyr_suggestions::registration(),
        #[cfg(feature = "plugin-completions")]
        lokyr_completions::registration(),
        #[cfg(feature = "plugin-quick-tips")]
        lokyr_quick_tips::registration(),
        #[cfg(feature = "plugin-settings")]
        lokyr_settings::registration(),
        #[cfg(feature = "plugin-plugin-manager")]
        lokyr_plugin_manager::registration(),
        #[cfg(feature = "plugin-automation")]
        lokyr_automation::registration(),
    ]
}
