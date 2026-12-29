# What the AGNOS desktop lacks for abacus

Read from the source of each repository on 2026-12-28, at aethersafha 0.18.5, dhancha 0.13.1, setu 0.9.2, rupa 0.2.2,
rekha 1.3.1, agnos 1.59.0. The clipboard and what it needed came later the same day, and then the first run on AGNOS.

## Run on AGNOS on 2026-12-28

The released abacus 1.1.0 on agnos 1.59.0 with aethersafha 0.18.6, in QEMU, which has no GPU. The keys and the pointer were
those of an emulated USB keyboard and mouse. Not run on hardware.

- Calculating, the graph, the converter by its boxes, the history, and that history again after closing and starting anew. Its
  file has the mode 0600. Text is in AGNOS's own Liberation Sans.
- Copy and paste with another program in both directions, a result chosen with the pointer, 2,049 bytes at once, and an answer
  that was pasted after abacus had been closed.
- The 6,018 lines of the bit check (`scripts/gates.sh`), calculated there: the bits of x86_64 on Linux.
- An idle abacus takes no time of the processor. aethersafha itself keeps one busy without a GPU.
- ⚠ Maximized at 2048 × 2048, the picture is 734 × 714 in the corner of a grey window: without a GPU a program's buffer holds 2 MB,
  and cylander keeps the shape of the window within that.

## Closed: what stood in the way of a first window

dhancha 0.13.1, released on 2026-12-28, has five of the six, and cylander the sixth. abacus 1.0.0 is built on both.

| Was missing | Now |
|---|---|
| Keys as characters: Enter typed "(" | `dh_loop_run` turns HID usages into characters of the US layout, and repeats a held key |
| A text field to calculate in | Selection, scrolling of a long text, a hint, moving by words |
| The loop of a program that keeps its widgets, and the wheel and arrow keys to lists | `dh_loop_run`, over any desktop that a *source* describes |
| A box to choose a unit from | `dh_combo_new` |
| Text in more than one size, its width, an ellipsis | `dh_widget_set_text_em`, `dh_text_width`, `dh_text_fit`, `dh_widget_set_elide` |
| A Wayland front end | [cylander](https://github.com/MacCracken/cylander): one window over Wayland and setu, for all programs. 0.1.0, released on 2026-12-28 |
| A clipboard | [takhti](https://github.com/MacCracken/takhti) 0.1.0 over setu 0.10.0, kept by aethersafha 0.18.6; cylander 0.2.0 has it on both desktops, dhancha 0.14.0 the keys. abacus 1.1.0 |
| Ctrl+C, X, V and A | aethersafha 0.18.6 hands these four to a program that asks for them |

## Missing, and a first window can do without

| Missing | Until then | Where it belongs |
|---|---|---|
| **Ctrl with any other key.** aethersafha keeps those chords | No going and deleting by words, no zoom by Ctrl and the wheel | setu, aethersafha (SK2, SK3) |
| **The desktop's theme.** A program is not told which one is set, nor that it changes | `theme` in `config.json`, as now | setu, aethersafha, dhancha |
| **A fixed-width font that scales.** AGNOS has Liberation Sans and the 8×16 bitmap font | Figures in Liberation Sans, whose digits are all as wide | agnos, rekha |
| A tooltip | The full text of a long entry is not seen | dhancha |
| The title, a least size (520 × 380) and closing one's own window | The launcher's name; a layout that survives 120 × 60 | setu, aethersafha (D9, D3) |
| Local time and a home for each user on AGNOS | Times in UTC, marked so; files in `/.abacus` | aethersafha (SH2, SH5), agnos |
| Fractions of a wheel step, pointer shapes, pointer leave, key repeat from the desktop | Whole steps, one arrow; repeat in the program | setu, aethersafha |
| A screen reader, HiDPI scale, input methods, keyboards other than US | Nothing. The Rust version had the first two, through egui | All of them |

## Found while building the window

| What | What abacus does | Where it belongs |
|---|---|---|
| Every letter's outline is made anew for every frame: 0.2 ms for a short text, 17 ms for a list | Keeps the coverage of each letter (`look.cyr`), the same px but where two touch | dhancha |
| `sd_canvas_stroke_path` takes 32 ms for a curve of 801 points | A line of its own (`graph.cyr`), 1 ms | sadish |
| `sd_fill_rect` writes px by px, a third of a frame at 1920 × 1080 | Copies the first row | sadish |
| A hint is in the font and size of its field, so a large field cuts it | Draws its own | dhancha |
| A widget made while a frame is drawn is lost with the frame's memory | Leaves the arena for it | dhancha, a word in its docs |
| setu does not compile for Windows | The feature `window`, left out where the bits are compared | setu |

## Small, and known how

- aethersafha has its launcher's entries in its source: one line for abacus in `main.cyr`, as thoth's. Tried in a copy of 0.18.6:
  `if (file_exists("/bin/abacus") == 1) { lnch_register("/bin/abacus", 11, "abacus"); }` lists it and starts it.
- agnos stages programs in `scripts/burn/stage-tools.sh`: one line.
- `zugot/marketplace/abacus.cyml` still builds the Rust version. `jalwa.cyml` is the model for a static binary.

## There already

A canvas with clipping and smooth lines for the graph, wheel and pointer events, buttons, tabs, a grid of labels, lists,
rupa's four themes, resizing, atomic private files, logging. The window of 800 × 560 fits into the 2 MB of a shared buffer
that AGNOS has without a GPU.

## Decided on 2026-12-28

1. Wayland lives in a library that every program can take up, cylander, and not in abacus.
2. dhancha's parts came first, as its 0.13.1.
3. The first window ships without a clipboard and without Ctrl chords. The clipboard is a library, takhti, and abacus
   1.1.0 only adds it.

## To decide

A fixed-width face for AGNOS: which one, and whether the kernel serves it as it does Liberation Sans. Not in the way of a
window.
