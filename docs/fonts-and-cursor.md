# Fonts and cursor

<sub>macOS · [`[font]`](CONFIGURATION.md#font), [`[cursor]`](CONFIGURATION.md#cursor)</sub>

Choose the font and the size of your terminal's text, and how its cursor looks, blinks and moves. Lokyr starts with macOS's own monospaced font, SF Mono, at 13 points, and has the icons that prompts and tools use, so you don't need a special font for them.

## Try it

See the monospaced fonts that your Mac has:

```sh
lokyr +list-fonts --monospace
```

Lokyr draws a line of text in each font, under its name · not released yet. Press Space for the next screen, and `q` to stop. Then write the name of the one you like in your config, and save the file:

```toml
[font]
family = "Menlo"
```

Every window shows the new font at once.

## What it gives you

- **Any font of your Mac**, with its own bold and italic faces, and its ligatures.
- **Icons with every font**, such as the ones of a shell's prompt or of `eza --icons`.
- **Lines and blocks that meet**: Lokyr draws the box characters itself, so that the frames of a program such as `htop` have no gaps.
- **A cursor that you find at a glance**: its shape, a slow fade, a slide to its new place, a band across its row, or a trail as it jumps · not released yet.

## Choose a font

- **By its name**: write it as [`family`](CONFIGURATION.md#family), the way Font Book shows it.
- **By its look**: `lokyr +list-fonts --family "Menlo"` lists a family's styles, each with a line of text · not released yet. Write the one you want as [`style`](CONFIGURATION.md#style), such as `"SemiBold"`.
- **From the command palette**: the [`font-picker`](https://pkg.lokyr.dev/plugins/sephiroth74/font-picker/) plugin lists your monospaced fonts, and shows each one in your panes as you move to it. Install it with `sleip add sephiroth74/font-picker`, then run **Choose Font…** from the palette, ⇧⌘P.

For Japanese, Chinese or Korean text in a font of its own, name it as [`non-ascii-family`](CONFIGURATION.md#non-ascii-family).

## Change the size of the text

Press ⌘+ to make the text bigger in every window, ⌘- to make it smaller, and ⌘0 to go back to your config's size. To change the size for good, write it as [`size`](CONFIGURATION.md#size).

## Turn off ligatures

A programming font can join characters such as `->` or `!=` into one drawing. To see each character on its own:

```toml
[font]
ligatures = false
```

## Change the cursor's shape

```toml
[cursor]
shape = "bar"              # block, bar, underline or hollow
smooth-blink = "subtle"    # fades out and in, rather than switching
```

Set [`blink`](CONFIGURATION.md#blink-1) to `false` for a steady cursor. A fade gives macOS more to draw while the cursor blinks, which [`smooth-blink`](CONFIGURATION.md#smooth-blink) puts in figures. A program can choose a shape of its own while it runs, as vim does in insert mode.

## Leave a trail as the cursor jumps

<sub>Platforms: macOS · not released yet</sub>

```toml
[cursor]
trail = true
```

**Try it**: open a long file in vim, and press `}` a few times. A streak in the cursor's color follows each jump, and is gone in a quarter of a second.

A step to the next cell leaves no trail, so what you type shows as fast as before. A program that prints by itself leaves none either.

## Find the cursor's row

Press ⌥⌘;, or choose View › Show Cursor Guide, and a band across the row shows where the cursor is. Press it again to hide the band. To have it always, set [`guide`](CONFIGURATION.md#guide) to `true`.

## Settings

| Key | What it sets |
|---|---|
| [`family`](CONFIGURATION.md#family), [`style`](CONFIGURATION.md#style), [`size`](CONFIGURATION.md#size) | The font of the text |
| [`bold-style`, `italic-style`, `bold-italic-style`](CONFIGURATION.md#bold-style-italic-style-bold-italic-style) | The faces of bold and italic text |
| [`line-height`, `cell-width`](CONFIGURATION.md#line-height-cell-width) | The room around the text |
| [`thin-strokes`](CONFIGURATION.md#thin-strokes), [`system-weight`](CONFIGURATION.md#system-weight) | How heavy the text looks |
| [`shape`](CONFIGURATION.md#shape), [`thickness`](CONFIGURATION.md#thickness), [`length`](CONFIGURATION.md#length) | The cursor's shape |
| [`blink`](CONFIGURATION.md#blink-1), [`smooth-blink`](CONFIGURATION.md#smooth-blink) | How it blinks |
| [`movement`](CONFIGURATION.md#movement), [`trail`](CONFIGURATION.md#trail) | How it moves |
| [`guide`](CONFIGURATION.md#guide), [`hdr`](CONFIGURATION.md#hdr) | How it stands out |

The settings window has them all, in its Font and Cursor sections. The cursor's color comes from your [theme](themes/authoring.md).

## Commands and keys

| Command | Default keys | What it does |
|---|---|---|
| [`font.bigger`](commands.md) | ⌘+, ⌘= | Makes the text a point larger, in every window |
| `font.smaller` | ⌘- | Makes the text a point smaller |
| `font.reset` | ⌘0 | Gives the text your config's size again |
| `window.toggle-cursor-guide` | ⌥⌘; | Shows or hides the band across the cursor's row |

## Limits

- **The trail and the fades** don't show with Reduce motion on, in System Settings › Accessibility › Display. The cursor then blinks and moves at once.
- **A cursor brighter than white**, with `hdr`, needs a display with extended dynamic range, such as the MacBook Pro's, and takes more of the battery.

## Troubleshooting

### A card says that the font isn't installed

**Why**: no font on your Mac has the name that `family` gives.

**Fix**: copy the name from the list, between quotes.

**Check**: `lokyr +list-fonts --family "Menlo"`, with your font's name, lists its styles.

### The prompt's icons look different from my Nerd Font's

**Why**: the font that you named isn't the Nerd Font but the plain one, such as `Hack` rather than `Hack Nerd Font`. Lokyr then draws the icons from the symbols that it includes.

**Fix**: name the Nerd Font, as `lokyr +list-fonts --monospace` lists it.

**Check**: `printf '\356\202\240 \357\201\273\n'` shows a branch and a folder.

### The cursor keeps the shape of a program that ended

**Why**: the program changed the shape and didn't give yours back, such as one that you stopped with `kill`.

**Fix**: ask for your own shape again:

```sh
printf '\033[0 q'
```

**Check**: the cursor has the shape of your config.

## See also

- [Configuration](CONFIGURATION.md#font), for every key of the font and the cursor
- [Making a theme](themes/authoring.md), for the cursor's colors
- [Copy, paste and scrolling](plugins/core-actions.md), the plugin whose commands change the text's size
