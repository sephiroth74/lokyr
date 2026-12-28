# Images

<sub>macOS · on by default · [`[terminal] image-memory`](CONFIGURATION.md#image-memory)</sub>

Programs can show pictures in the terminal, between your commands: a photo, a chart, a file manager's previews, or an animated GIF. An image sits on the text's cells. It scrolls with your commands into the scrollback, and moves with its text when the window changes size.

## Try it

You need nothing but your Mac. The first command makes a small PNG of the Preview app's icon, and the second sends it to the terminal:

```sh
sips -s format png -Z 256 --out /tmp/icon.png \
  /System/Applications/Preview.app/Contents/Resources/AppIcon.icns
printf '\033]1337;File=inline=1;width=16:%s\a\n' "$(base64 < /tmp/icon.png)"
```

The icon shows under the command, 16 cells wide.

## What it gives you

- **Three protocols**, so that most programs that show images work: the [graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/), [OSC 1337](https://iterm2.com/documentation-images.html), and [sixel](https://vt100.net/docs/vt3xx-gp/chapter14.html) · not released yet.
- **Animations**, such as a GIF that `kitten icat` shows, play in the pane. · not released yet
- **Images over ssh**: a program on a server shows them as one on your Mac does.
- **Images inside tmux**, in plain `tmux` and in the tabs of `tmux -CC`. · not released yet
- **Previews in file managers**, such as `yazi`.

## Choose a program

| Program | Try | What it's good at |
|---|---|---|
| `kitten icat` | `kitten icat photo.jpg` | Photos, and animated GIFs |
| [`chafa`](https://hpjansson.org/chafa/) | `chafa -f kitty photo.jpg`, or `chafa -f sixel photo.jpg` · not released yet | Many formats, SVG among them |
| [`timg`](https://timg.sh/) | `timg -pk --grid=3 *.jpg` | Several images in a grid |
| `img2sixel`, of libsixel | `img2sixel photo.jpg` · not released yet | Sixel alone |
| [`lsix`](https://github.com/hackerb9/lsix) | `lsix` · not released yet | Every image of a folder, small, with its name |
| [`yazi`](https://yazi-rs.github.io) | `yazi` | A file manager that shows the image you point at |

Checked in December 2026 with kitten 0.51.1, chafa 1.18.3, timg 1.6.3, libsixel 1.8.7, lsix 1.9.1 and yazi 26.9.1. `brew install chafa timg libsixel lsix yazi` installs all of them but `kitten`.

## Play an animation

```sh
kitten icat cat.gif
```

Each frame shows for its own time, and the GIF starts again when it ends · not released yet. Add `--loop 1` to play it once. An animation that has ended, is scrolled out of view, or is in a tab that doesn't show takes no processor time.

## Remove an image

`kitten icat --clear` removes the images on the screen and leaves the text. ⌘K clears the pane, its images too.

## Show images inside tmux

`kitten icat` works inside tmux as it is · not released yet. For `timg` and `chafa`, and for a tmux that runs on a server, add a line to `~/.tmux.conf`: [tmux control mode](tmux.md#show-images) tells which.

## Show images over ssh

Run the program on the server, as you would on your Mac. The image travels in the program's output, so a large one takes as long as a file of its size.

## Give images more memory, or none

Each pane keeps up to 64 MiB of images. When a new one doesn't fit, the oldest go first. To keep more of them, or to play a long animation whole, make the memory larger:

```toml
[terminal]
image-memory = 256    # MiB for each pane's images; 0 shows none
```

It applies to the panes that you open after you save the file. With `0`, Lokyr reports to programs that it shows no images, and those that ask show blocks of color or text instead.

## Settings

- [`image-memory`](CONFIGURATION.md#image-memory): the memory that a pane's images can take, `64` MiB by default. In the settings window, it's in the Terminal section.

For an image of your own behind the text, such as a photo, see [Show an image behind the text](windows-and-tabs.md#show-an-image-behind-the-text).

## How it works

A program writes the image in its output, in an [escape sequence](escape-codes.md#the-keyboard-and-graphics), and says how many cells it covers. Lokyr keeps the image as it came, such as a compressed JPEG, and decodes it when it shows.

- **Text and images**: an image shows under the text or over it, as its program asks. Text written over a sixel image takes its place there · not released yet. The images of the other two protocols stay whole.
- **Files by their path**: on your Mac, `kitten icat` can name a PNG file, a temporary file or shared memory rather than sending the image, which is quicker · not released yet. Lokyr refuses them while a program such as `ssh`, `docker` or `tmux` runs in the pane, so that no other machine can have a file of yours read. `kitten icat` sends the image instead. [Security](SECURITY.md#terminal-defaults) has the rules.
- **What it costs**: the images that show also take memory of the graphics card, about 5 bytes for each pixel that they cover. An animation draws a frame of the window for each of its own while it plays. A pane without images pays nothing.

## Limits

- **An image of more than 16.7 million pixels**, 4096 × 4096, shows nothing. A sixel image can be 4096 pixels wide and 4096 high at most.
- **An animated GIF sent through OSC 1337**, as `imgcat` does, shows its first frame. Use `kitten icat` to play it.
- **Copying takes the text alone**: an image isn't part of what you select.
- **Images aren't kept when you quit**, with the [scrollback restored](windows-and-tabs.md#open-your-windows-again-when-lokyr-starts) too.

## Troubleshooting

### A program shows blocks of color, or nothing, in place of the image

**Why**: the program doesn't know that Lokyr shows images, or was told that it doesn't, by an `image-memory` of `0` or by tmux.

**Fix**: name the protocol yourself, such as `chafa -f kitty` or `timg -pk`. Inside tmux, see [Show images](tmux.md#show-images).

**Check**: `lokyr +show-config | grep image-memory` prints a number above `0`.

### A photo shows nothing

**Why**: it has more than 16.7 million pixels, as the photos of many phones have, and the program sent it whole.

**Fix**: show it with `kitten icat`, which makes a large photo as wide as the window first, or make a smaller copy:

```sh
sips -Z 4000 photo.jpg --out /tmp/photo.jpg
```

**Check**: `sips -g pixelWidth -g pixelHeight /tmp/photo.jpg` prints no side above 4000.

### An image is gone from the scrollback, or an animation starts again before its end

**Why**: the pane's images reached `image-memory`. The oldest images went, and the animation plays the frames that fit.

**Fix**: [give images more memory](#give-images-more-memory-or-none), and open a new pane.

### In tmux, a large sixel image shows nothing

**Why**: tmux drops an escape sequence longer than its `input-buffer-size`, 1 MiB by default, and a sixel image can be longer.

**Fix**: show the image smaller, such as `chafa -f sixel --size 80x40 photo.jpg`, or raise tmux's limit:

```sh
tmux set -s input-buffer-size 4194304
```

**Check**: `tmux show -s input-buffer-size` prints `input-buffer-size 4194304`.

## For program authors

- **Ask before you send.** The primary attributes, `CSI c`, report `4` when Lokyr shows sixel · not released yet, and the graphics protocol has a [query](https://sw.kovidgoyal.net/kitty/graphics-protocol/#querying-support-and-available-transmission-mediums). Neither answers yes with an `image-memory` of `0`.
- **What Lokyr supports** of each protocol is in the [escape codes](escape-codes.md#the-keyboard-and-graphics).

## See also

- [tmux control mode](tmux.md#show-images), for images inside tmux
- [Mouse and selection](mouse-and-selection.md#drop-files-and-text), for files and images that you drop on a pane
- [Screenshots](screenshots.md#inline-images), with images from `chafa` and `yazi`
