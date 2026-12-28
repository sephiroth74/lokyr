//! The keymap: bindings of keys, and of the wheel, to commands, in the
//! contexts that their `when` names, and the resolution of the keys that the
//! user presses, sequences of them included, before they reach the encoder.
//!
//! A binding's keys are a combination, as `cmd+shift+]`, or a sequence of
//! them, as `ctrl+a>c`. A combination names its modifiers, `cmd`, `ctrl`,
//! `alt` or `opt`, and `shift`, and its key: the character that the key
//! types without any modifier, Shift neither, as `]` in `cmd+shift+]`; a
//! named key, as `enter` or `f5`; or a step of the wheel, `wheel-up`, or the
//! left button's click, `click`, its fourth in a row, `quadruple-click`, or
//! the trackpad's harder press, `force-click`, alone.
//! A key matches a binding of its layout's character, or else of the US
//! layout's character at its place, so that the bindings reach the keys of
//! any layout. A binding of a character that the US layout types with
//! Shift, of no `shift`, is that key with Shift: `cmd+}` is `cmd+shift+]`,
//! which it takes the place of, as ⇧⌘] runs it.
//!
//! A binding whose keys start with `global:`, as `global:ctrl+\``, takes
//! its key from every app, as the system gives it, by its place on the
//! keyboard, as the US layout has it; the keymap of the windows leaves it
//! out.

use std::collections::BTreeSet;

use lokyr_vt_core::input::{Key, Wheel};

pub use lokyr_plugin_sdk::keys::{
    CONTEXTS, Combo, Direction, GLOBAL, Mods, Named, Press, When, check_typed_keys,
    is_panel_context, keys_of, macos_text, parse_global, parse_keys, same_keys,
};

use crate::commands::{Args, Value};
use crate::config::{ArgValue, KeyBinding, KeyValue, KeysConfig};

/// The global bindings of the config's `[keys]`, of the keys that
/// [`GLOBAL`] starts, each with the command that it runs, in the order of
/// their keys; those that do not read, which the config's reading
/// checked, are left out.
pub fn global_bindings(config: &KeysConfig) -> Vec<(Combo, Invocation)> {
    config
        .bindings
        .iter()
        .filter_map(|(keys, value)| {
            let combo = parse_global(keys.strip_prefix(GLOBAL)?).ok()?;
            let invocation = match value {
                KeyValue::Command(command) => Invocation {
                    command: command.clone(),
                    args: Args::new(),
                },
                KeyValue::Binding(binding) => from_config(&[combo], binding).invocation,
                KeyValue::Unbound(_) | KeyValue::Bindings(_) => return None,
            };
            Some((combo, invocation))
        })
        .collect()
}

/// The names of the context that hold, where a key is pressed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    holding: BTreeSet<String>,
}

impl Context {
    /// The context in which the names of `holding` hold.
    pub fn new<'a>(holding: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            holding: holding.into_iter().map(str::to_owned).collect(),
        }
    }

    /// Has `name` hold too.
    pub fn hold(&mut self, name: impl Into<String>) {
        self.holding.insert(name.into());
    }

    /// Whether `name` holds.
    pub fn holds(&self, name: &str) -> bool {
        self.holding.contains(name)
    }

    /// Whether `when` holds in the context.
    pub fn holds_when(&self, when: &When) -> bool {
        when.holds(&|name| self.holds(name))
    }
}

/// A command and its arguments, which a binding runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Invocation {
    /// The command's name.
    pub command: String,
    /// Its arguments.
    pub args: Args,
}

/// A binding: its keys, the command that it runs, and the context in which
/// it holds, every context without a `when`.
#[derive(Clone, Debug, PartialEq)]
pub struct Binding {
    /// Its keys.
    pub keys: Vec<Combo>,
    /// The command that it runs.
    pub invocation: Invocation,
    /// The context in which it holds.
    pub when: Option<When>,
}

impl Binding {
    fn holds(&self, context: &Context) -> bool {
        self.when
            .as_ref()
            .is_none_or(|when| context.holds_when(when))
    }
}

/// The bindings, the defaults first and then the user's, of which the last
/// that holds wins.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keymap {
    bindings: Vec<Binding>,
    /// How many of the bindings, from the first, are the defaults.
    defaults: usize,
}

impl Keymap {
    /// A keymap of `defaults`.
    pub fn new(defaults: Vec<Binding>) -> Self {
        Self {
            defaults: defaults.len(),
            bindings: defaults,
        }
    }

    /// The keymap of `defaults`, with the bindings of the config's `[keys]`
    /// over them: an entry of `false` takes the defaults of its keys away,
    /// in every context, and the others bind theirs after the defaults, so
    /// that they win where they hold. The config's reading checked them.
    /// The global bindings are not the windows'.
    pub fn with_config(defaults: Vec<Binding>, config: &KeysConfig) -> Self {
        let mut keymap = Self::new(defaults);
        for (keys, value) in &config.bindings {
            if keys.starts_with(GLOBAL) {
                continue;
            }
            let Ok(keys) = parse_keys(keys) else {
                continue;
            };
            let bindings = match value {
                KeyValue::Command(command) => vec![Binding {
                    keys: keys.clone(),
                    invocation: Invocation {
                        command: command.clone(),
                        args: Args::new(),
                    },
                    when: None,
                }],
                KeyValue::Unbound(_) => {
                    keymap.unbind(&keys);
                    Vec::new()
                }
                KeyValue::Binding(binding) => vec![from_config(&keys, binding)],
                KeyValue::Bindings(bindings) => bindings
                    .iter()
                    .map(|binding| from_config(&keys, binding))
                    .collect(),
            };
            for binding in bindings {
                keymap.bind(binding);
            }
        }
        keymap
    }

    /// Takes away the bindings of `keys`, in every context, however they
    /// write them, as `cmd+}` those of `cmd+shift+]`.
    pub fn unbind(&mut self, keys: &[Combo]) {
        let (mut at, mut defaults) = (0, 0);
        self.bindings.retain(|binding| {
            let kept = !same_keys(&binding.keys, keys);
            if kept && at < self.defaults {
                defaults += 1;
            }
            at += 1;
            kept
        });
        self.defaults = defaults;
    }

    /// Adds `binding`, which wins over those before it where both hold.
    pub fn bind(&mut self, binding: Binding) {
        self.bindings.push(binding);
    }

    /// The bindings, in their order.
    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    /// Whether a binding looks at the context `name`.
    pub fn mentions(&self, name: &str) -> bool {
        self.bindings.iter().any(|binding| {
            binding
                .when
                .as_ref()
                .is_some_and(|when| when.mentions(name))
        })
    }

    /// The keys that a menu's item shows for `command`, run without
    /// arguments: of its bindings of one key, in every context, whose key
    /// no later binding takes, alone or as the first of a sequence, as a
    /// menu takes its item's key before the bindings see it, the user's
    /// last, or else the defaults' first.
    pub fn shortcut(&self, command: &str) -> Option<Combo> {
        self.shortcut_with(command, &Args::new())
    }

    /// The keys that run `command` with `args`, as [`Keymap::shortcut`]
    /// finds them for a command without arguments.
    pub fn shortcut_with(&self, command: &str, args: &Args) -> Option<Combo> {
        let shown = |at: usize| {
            let binding = &self.bindings[at];
            let [combo] = binding.keys[..] else {
                return None;
            };
            let ours = binding.invocation.command == command
                && binding.invocation.args == *args
                && binding.when.is_none()
                && matches!(combo.press, Press::Char(_) | Press::Named(_));
            let taken = self.bindings[at + 1..].iter().any(|later| {
                later
                    .keys
                    .first()
                    .is_some_and(|first| first.canonical() == combo.canonical())
            });
            (ours && !taken).then_some(combo)
        };
        (self.defaults..self.bindings.len())
            .rev()
            .find_map(shown)
            .or_else(|| (0..self.defaults).find_map(shown))
    }

    /// The key that runs `command` without arguments where the contexts
    /// `held` hold: of its bindings of one key, whose key runs it there
    /// rather than another binding's, the user's last, or else the
    /// defaults' first.
    pub fn key_in(&self, command: &str, held: &[&str]) -> Option<Combo> {
        let context = Context::new(held.iter().copied());
        let runs = |at: usize| {
            let binding = &self.bindings[at];
            let [combo] = binding.keys[..] else {
                return None;
            };
            let ours = |binding: &Binding| {
                binding.invocation.command == command && binding.invocation.args.is_empty()
            };
            (ours(binding)
                && binding.holds(&context)
                && matches!(combo.press, Press::Char(_) | Press::Named(_))
                && self.exact(&[combo], &context).is_some_and(ours))
            .then_some(combo)
        };
        (self.defaults..self.bindings.len())
            .rev()
            .find_map(runs)
            .or_else(|| (0..self.defaults).find_map(runs))
    }

    /// The key that runs `command` without arguments in a pane where `when`,
    /// the command's own context, holds, as [`Keymap::key_in`] finds it.
    pub fn key_where(&self, command: &str, when: &When) -> Option<Combo> {
        let mut held = vec!["pane.focused"];
        names_held(when, true, &mut held);
        self.key_in(command, &held)
    }

    /// The binding of `keys` that holds in `context`, the last of them.
    fn exact(&self, keys: &[Combo], context: &Context) -> Option<&Binding> {
        self.bindings
            .iter()
            .rev()
            .find(|binding| same_keys(&binding.keys, keys) && binding.holds(context))
    }

    /// Whether a binding that holds in `context` starts with `keys`, and
    /// goes on.
    fn continues(&self, keys: &[Combo], context: &Context) -> bool {
        self.bindings.iter().any(|binding| {
            binding.keys.len() > keys.len()
                && same_keys(&binding.keys[..keys.len()], keys)
                && binding.holds(context)
        })
    }
}

/// Adds to `names` those that `when` has hold for it to be `value`, both of
/// an `||`.
fn names_held<'a>(when: &'a When, value: bool, names: &mut Vec<&'a str>) {
    match when {
        When::Name(name) => names.extend(value.then_some(name.as_str())),
        When::Not(when) => names_held(when, !value, names),
        When::And(a, b) | When::Or(a, b) => {
            names_held(a, value, names);
            names_held(b, value, names);
        }
    }
}

/// The arguments of a command that the config's binding writes, `args`.
pub fn args_of(args: &std::collections::BTreeMap<String, ArgValue>) -> Args {
    args.iter()
        .map(|(name, value)| {
            let value = match value {
                ArgValue::Boolean(value) => Value::Boolean(*value),
                ArgValue::Integer(value) => Value::Integer(*value),
                ArgValue::Number(value) => Value::Number(*value),
                ArgValue::String(value) => Value::String(value.clone()),
            };
            (name.clone(), value)
        })
        .collect()
}

/// The binding of `keys` that the config's `binding` writes.
fn from_config(keys: &[Combo], binding: &KeyBinding) -> Binding {
    let args = args_of(&binding.args);
    Binding {
        keys: keys.to_vec(),
        invocation: Invocation {
            command: binding.command.clone(),
            args,
        },
        when: binding
            .when
            .as_deref()
            .and_then(|when| When::parse(when).ok()),
    }
}

/// A key as it is pressed: its modifiers, what it presses as its layout
/// has it, and what the US layout's key at its place would.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pressed {
    /// The modifiers held.
    pub mods: Mods,
    /// What it presses, as its layout has it.
    pub press: Press,
    /// What the US layout's key at its place presses, if another.
    pub us: Option<Press>,
}

impl Pressed {
    /// The key `key`, as the encoder names it, of `mods`, whose place on
    /// the US layout types `us`: `None` for a modifier or a lock, which no
    /// binding takes.
    ///
    /// The US layout's character stands in for a character past ASCII, as
    /// the Italian layout's `è` for `[` and the Russian one's `й` for `q`,
    /// and for ASCII's punctuation, as the Italian `+` for `]`, unless it
    /// is a letter or a digit; never for an ASCII letter or digit. A key
    /// that types one of them is the user's, wherever the layout puts it,
    /// so that AZERTY's `a`, at the US layout's `q`, and Dvorak's `'`, are
    /// no `q`.
    pub fn key(key: Key, mods: Mods, us: Option<char>) -> Option<Self> {
        let press = match key {
            Key::Char(' ') => Press::Named(Named::Space),
            Key::Char(character) => {
                Press::Char(character.to_lowercase().next().unwrap_or(character))
            }
            Key::Enter => Press::Named(Named::Enter),
            Key::Tab => Press::Named(Named::Tab),
            Key::Backspace => Press::Named(Named::Backspace),
            Key::Escape => Press::Named(Named::Escape),
            Key::Delete => Press::Named(Named::Delete),
            Key::Insert => Press::Named(Named::Insert),
            Key::Home => Press::Named(Named::Home),
            Key::End => Press::Named(Named::End),
            Key::PageUp => Press::Named(Named::PageUp),
            Key::PageDown => Press::Named(Named::PageDown),
            Key::Up => Press::Named(Named::Up),
            Key::Down => Press::Named(Named::Down),
            Key::Left => Press::Named(Named::Left),
            Key::Right => Press::Named(Named::Right),
            Key::F(number) => Press::Named(Named::F(number)),
            _ => return None,
        };
        let us = us
            .filter(|us| match press {
                Press::Char(own) if own.is_ascii_alphanumeric() => false,
                Press::Char(own) if own.is_ascii() => !us.is_ascii_alphanumeric(),
                _ => true,
            })
            .map(|character| Press::Char(character.to_lowercase().next().unwrap_or(character)))
            .filter(|&us| us != press);
        Some(Self { mods, press, us })
    }

    /// The left button's click with `mods`.
    pub fn click(mods: Mods) -> Self {
        Self {
            mods,
            press: Press::Click,
            us: None,
        }
    }

    /// The left button's fourth click in a row with `mods`, or one after
    /// it.
    pub fn quadruple_click(mods: Mods) -> Self {
        Self {
            mods,
            press: Press::QuadrupleClick,
            us: None,
        }
    }

    /// The trackpad's press past the click, a force click, with `mods`.
    pub fn force_click(mods: Mods) -> Self {
        Self {
            mods,
            press: Press::ForceClick,
            us: None,
        }
    }

    /// A step of the wheel `wheel`, with `mods`.
    pub fn wheel(wheel: Wheel, mods: Mods) -> Self {
        let direction = match wheel {
            Wheel::Up => Direction::Up,
            Wheel::Down => Direction::Down,
            Wheel::Left => Direction::Left,
            Wheel::Right => Direction::Right,
        };
        Self {
            mods,
            press: Press::Wheel(direction),
            us: None,
        }
    }

    /// The combinations that it makes, its layout's first.
    fn combos(self) -> impl Iterator<Item = Combo> {
        let combo = |press| Combo {
            mods: self.mods,
            press,
        };
        std::iter::once(combo(self.press)).chain(self.us.map(combo))
    }
}

/// What a key does, as the keymap resolves it.
#[derive(Clone, Debug, PartialEq)]
pub enum Resolved {
    /// It runs a command.
    Run(Invocation),
    /// It starts or goes on with a sequence, which waits for the next key.
    Pending,
    /// It goes to the program, after the keys of a sequence that it did
    /// not go on with, which go first, as many as this tells.
    Program {
        /// The keys of the sequence before it, which go first.
        before: usize,
    },
}

/// The keys of a sequence that wait for the next, in a window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolver {
    pending: Vec<Combo>,
}

impl Resolver {
    /// A resolver without a sequence under way.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a sequence waits for its next key.
    pub fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Resolves `pressed`, in `context`, after the keys of the sequence
    /// that waits: a binding of the keys, with either of its combinations,
    /// runs; a sequence that goes on waits; otherwise the key goes to the
    /// program, after those that waited.
    pub fn press(&mut self, keymap: &Keymap, pressed: Pressed, context: &Context) -> Resolved {
        for combo in pressed.combos() {
            let mut keys = self.pending.clone();
            keys.push(combo);
            if let Some(binding) = keymap.exact(&keys, context) {
                self.pending.clear();
                return Resolved::Run(binding.invocation.clone());
            }
            if keymap.continues(&keys, context) {
                self.pending = keys;
                return Resolved::Pending;
            }
        }
        let before = self.pending.len();
        self.pending.clear();
        Resolved::Program { before }
    }
}

#[cfg(test)]
mod tests;
