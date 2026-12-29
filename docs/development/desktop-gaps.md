# What the AGNOS desktop lacks for abacus

Read from the source of each repository on 2026-12-28, at aethersafha 0.18.5, dhancha 0.13.1, setu 0.9.2, rupa 0.2.2,
rekha 1.3.1, agnos 1.59.0. Nothing was run on AGNOS.

## Closed: what stood in the way of a first window

dhancha 0.13.1, released on 2026-12-28, has five of the six. abacus is pinned to it.

| Was missing | Now |
|---|---|
| Keys as characters: Enter typed "(" | `dh_loop_run` turns HID usages into characters of the US layout, and repeats a held key |
| A text field to calculate in | Selection, scrolling of a long text, a hint, moving by words |
| The loop of a program that keeps its widgets, and the wheel and arrow keys to lists | `dh_loop_run`, over any desktop that a *source* describes |
| A box to choose a unit from | `dh_combo_new` |
| Text in more than one size, its width, an ellipsis | `dh_widget_set_text_em`, `dh_text_width`, `dh_text_fit`, `dh_widget_set_elide` |
| A Wayland front end | [cylander](https://github.com/MacCracken/cylander): one window over Wayland and setu, for all programs. 0.1.0 is written and not released; a text field of dhancha's took a key through it |

## Missing, and a first window can do without

| Missing | Until then | Where it belongs |
|---|---|---|
| **Clipboard.** None of setu's 12 messages carries one, and no Wayland client here has it either | No copy and paste. In a calculator this is missed soon | setu, aethersafha (D9), dhancha |
| **Ctrl with a letter.** aethersafha keeps every Ctrl chord | No Ctrl+C, Ctrl+V, Ctrl+A | setu, aethersafha (SK2, SK3) |
| **The desktop's theme.** A program is not told which one is set, nor that it changes | `theme` in `config.json`, as now | setu, aethersafha, dhancha |
| **A fixed-width font that scales.** AGNOS has Liberation Sans and the 8×16 bitmap font | Figures in Liberation Sans, whose digits are all as wide | agnos, rekha |
| A tooltip | The full text of a long entry is not seen | dhancha |
| The title, a least size (520 × 380) and closing one's own window | The launcher's name; a layout that survives 120 × 60 | setu, aethersafha (D9, D3) |
| Local time and a home for each user on AGNOS | Times in UTC, marked so; files in `/.abacus` | aethersafha (SH2, SH5), agnos |
| Fractions of a wheel step, pointer shapes, pointer leave, key repeat from the desktop | Whole steps, one arrow; repeat in the program | setu, aethersafha |
| A screen reader, HiDPI scale, input methods, keyboards other than US | Nothing. The Rust version had the first two, through egui | All of them |

## Small, and known how

- aethersafha has its launcher's entries in its source: one line for abacus in `main.cyr`, as thoth's.
- agnos stages programs in `scripts/burn/stage-tools.sh`: one line.
- `zugot/marketplace/abacus.cyml` still builds the Rust version. `jalwa.cyml` is the model for a static binary.

## There already

A canvas with clipping and smooth lines for the graph, wheel and pointer events, buttons, tabs, a grid of labels, lists,
rupa's four themes, resizing, atomic private files, logging. The window of 800 × 560 fits into the 2 MB of a shared buffer
that AGNOS has without a GPU.

## Decided on 2026-12-28

1. Wayland lives in a library that every program can take up, cylander, and not in abacus.
2. dhancha's parts came first, as its 0.13.1.
3. The first window ships without a clipboard and without Ctrl chords. The clipboard is abacus 3.1.0; its first step is a
   message of setu's.

## To decide

A fixed-width face for AGNOS: which one, and whether the kernel serves it as it does Liberation Sans. Not in the way of a
window.
