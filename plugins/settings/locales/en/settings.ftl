# The settings window's page of the config's keys.
page-settings = Settings
page-keys = Keys
page-themes = Themes
themes-editor = Editor
editor-theme = Theme
editor-no-theme = No theme
editor-read-only = Theme is read-only, duplicate it first
editor-itermcolors = Theme is an iTerm2 file, convert it to Lokyr's format first
editor-reset = Reset
editor-guide = Guide for theme authors
editor-unknown = Unknown to Lokyr
editor-filter = Filter the tokens
editor-rule = rule: { $rule }
editor-open = Open its line in the editor
editor-copy = Copy its line, to paste into a theme
editor-copied = Copied: { $line }
editor-window = Window
editor-panel = A Plugin's Panel
part-tabs = Tab bar
part-terminal = Terminal
part-scrollbar = Scroll bar
part-panes = Panes
part-panel = Panel
part-texts = Texts
part-field = Fields
part-toggles = Toggles
part-segments = Segmented control
part-list = List
part-progress = Progress
part-tooltip = Tooltip
part-buttons = Buttons
part-callouts = Callouts, tags and keys
sample-title = Backups
sample-about = Keeps a copy of your sessions every night.
sample-folder = Folder
sample-compress = Compress
sample-encrypt = Encrypt
sample-notify = Notify When Done
sample-verify = Verify
sample-files = Files
sample-schedule = Schedule
sample-log = Log
sample-uploading = Uploading…
sample-paused = Paused
sample-failed = Failed
sample-succeeded = Last backup succeeded
sample-warning = The disk is almost full
sample-never = Never restored
sample-tooltip = Back up now
sample-more = More Info
sample-restore = Restore
sample-cancel = Cancel
sample-delete = Delete
sample-back-up = Back Up
sample-callout = The last backup is a week old.
sample-active = Active
themes-description = Every theme, of a preview of its colors: a click uses it for its appearance, in your config's [theme]. Your own themes are those of the themes' folder beside your config, which View › Open Themes Folder opens, and into which Import… copies .itermcolors and .toml themes.
themes-light = Light
themes-dark = Dark
themes-loading = Reading the themes…
themes-import = Import…
themes-lacks = Extends “{ $name }”, which Lokyr doesn't have
themes-folder = Show in Finder
themes-new = New…
themes-filter = Search Themes
themes-filter-none = No theme has these words in its name.
themes-filter-none-line = Try fewer words, or part of a name, such as “solar” or “dark”.
# A theme's card's context menu.
theme-use = Use
theme-edit = Edit
theme-duplicate = Duplicate…
theme-rename = Rename…
theme-both-message = Use “{ $name }” for the { $variant ->
    [light] light
   *[dark] dark
} appearance alone, or for both?
theme-both-detail = The { $variant ->
    [light] dark
   *[dark] light
} appearance is in force, which keeps its own theme unless “{ $name }” is used for both.
theme-light-only = Light Only
theme-dark-only = Dark Only
theme-both = Light and Dark
theme-both-cancel = Cancel

# The sidebar's groups' headings: Lokyr's own sections, its plugins', and
# those of the plugins that you installed.
sidebar-lokyr = Lokyr
sidebar-built-in = Built-In Plugins
sidebar-third-party = Third-Party Plugins

# The sidebar's sections, the config's, then the plugins'.
section-font = Font
section-text = Text
section-cursor = Cursor
section-window = Window
section-interface = Interface
section-slots = Slots
section-terminal = Terminal
section-scrollback = Scrollback
section-keyboard = Keyboard
section-clipboard = Clipboard
section-links = Links
section-bell = Bell
section-notifications = Notifications
section-agents = Agents
section-sessions = Sessions
section-theme = Theme
section-app = App
section-updates = Updates
section-debug = Debug
section-triggers = Triggers
section-plugin-tabs = Tabs
section-plugin-splits = Splits
section-plugin-quick-terminal = Quick Terminal
section-plugin-search = Find
section-plugin-command-header = Command Header
section-plugin-blocks = Blocks
section-plugin-quick-tips = Quick Tips
section-plugin-links = Hints and Smart Selection
section-plugin-suggestions = Command Suggestions
section-plugin-completions = Completions

# A replaced plugin's section, of the plugin that replaces it.
settings-replaced = { $plugin } replaces this plugin while it runs: these settings apply while it is off.
# A key.
settings-plugin = Of the plugin { $plugin }
# The switch that turns a plugin's section's plugin on or off, and what it
# does, of the section's title.
settings-plugin-on = Enabled
settings-plugin-on-about = Turns { $plugin } on or off. While it is off, its settings are dimmed, and apply once you turn it on.
setting-unset = Not set
setting-platforms = { $platforms }
# A key that applies of another's value alone, which its row shows dimmed while the other has another, as `header` of `pill`.
setting-applies-when = Applies when { $key } is { $values }
settings-none = No setting to show.
settings-search = Search
keys-filter = Filter the bindings
keys-filter-none = No binding holds the filter's words.
keys-filter-none-line = Try a command's name, its keys as ⇧⌘N or as cmd+shift+n, or fewer words.
settings-no-match = No setting matches the search.
settings-no-match-line = Try other words, or fewer of them.
setting-reset = Reset
setting-not-a-number = It takes a number.
setting-not-whole = It takes a whole number.
setting-not-a-boolean = It takes true or false.
section-keys = Keys
keys-description = Every binding of keys, the defaults and your config's, by its command's category. Click a binding's keys and press the new shortcut: Lokyr writes the new keys into your config, and `false` for a default's old ones. Remove takes a default away, writing `false`, or takes your own binding away; Restore gives a default back; Add binds a shortcut to a command. macOS's own shortcuts, as Quit's ⌘Q, stay as they are.
binding-nothing = Takes nothing
binding-detailed = Of arguments, a context or several commands, as the file tells.
binding-remove = Remove
binding-restore = Restore
binding-removed = { $title }, taken away
binding-when = in { $when }
binding-system = a shortcut of macOS's own
binding-yours = your config
binding-keys = The binding's keys: press a shortcut
binding-press = Press a shortcut
binding-add = Add…
binding-new-title = New Binding
binding-shortcut = Shortcut
binding-command = Command
binding-choose = Choose a command
binding-taken = { $keys } runs { $title } now: Add takes it for this command.
binding-already = { $keys } runs { $title } already: there is nothing to add.
binding-taken-system = { $keys } is a shortcut of macOS's own, which no binding takes.
binding-cancel = Cancel
binding-confirm = Add
binding-change = { $keys }: click to change
binding-shared = { $keys } is also the default of { $titles }: taking it away here would take it from them too.
binding-taken-again = { $keys } runs { $title } now: press it again to take its place.
category-app = Lokyr
category-windows = Windows
category-tabs = Tabs
category-panes = Panes
category-input = Input
category-clipboard = Clipboard
category-edit = Edit
category-find = Find
category-view = View
category-other = Other
bindings-none = Your config binds no keys of its own: the defaults apply.
settings-file-error-at = Your config file does not read at line { $line }, column { $column }: { $message }. The settings are those that applied last, and the page writes nothing until the file reads.
settings-file-error = Your config file does not read: { $message }. The settings are those that applied last, and the page writes nothing until the file reads.
setting-more-info = More info
setting-docs = Documentation
setting-list-remove = Remove
# A table of a list's texts, such as the folders of the sessions'
# switcher: a row each, the add and the remove buttons under them; the
# names that VoiceOver reads; and why a text is refused.
setting-table-item-label = { $key }, row { $row }
setting-table-new = New value
setting-table-new-label = A new value of { $key }
setting-table-add = Add a value to { $key }
setting-table-remove = Remove the selected value of { $key }
setting-table-folder = Choose a folder for { $key }
setting-image = Choose an image for { $key }
setting-table-taken = { $text } is in the list already.
# A map's editor, such as the hints' patterns: each entry's name, its
# fields, Remove, and the new entry's fields and Add; the names that
# VoiceOver reads; and why an entry is refused.
setting-entry-name = Name
setting-entry-name-label = The name of an entry of { $key }
setting-entry-remove-label = Remove { $name }
setting-entry-field-required = Required
setting-entry-field-optional = Optional
setting-entry-new = New entry
setting-entry-new-label = The name of a new entry of { $key }
setting-entry-new-field-label = The new entry's { $field }
setting-entry-add = Add
setting-entry-unnamed = An entry needs a name.
setting-entry-taken = Another entry is named { $name }.
setting-entry-required = { $field } can't be empty.
