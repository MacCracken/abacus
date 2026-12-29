# 3. The window: widgets for input, one canvas for the look

2026-12-28. Accepted.

## Context

The Rust version drew itself with egui, anew for every frame. dhancha keeps a tree of widgets with a look of its own: square
buttons with a border, an accent fill for what is chosen. The design of abacus is older than that and is a part of what is
ported: one axis that all text begins at, a seal before the answer, fields that are a line, lists of whole lines.

## Decision

- **What takes input is a widget of dhancha**: fields, boxes, lists, buttons. Their keys, focus, selection and scrolling are
  those of every other program on the desktop.
- **How it looks is drawn by one canvas for each view, below the widgets**, from the state of the application. A button is
  a widget without text or border over a place where the canvas has drawn one.
- **Widgets are made once.** A view is a choice of them, and each frame puts them in their places from the size of the
  window. Nothing is laid out by dhancha but the lines of a list.
- **`src/lib.cyr` knows nothing of the window.** The engine is checked on Windows too, where the window does not compile.
- **What is written is told to a witness** (`AW_WITNESS`), so that the tests can ask what is seen and where, and click on it
  by its text, as those of the Rust version did.

## Consequences

- The pictures of 1.0.0 are those of 2026.12.26, but for the font.
- A frame takes 6 ms at 800 × 560 and 12 ms at 1920 × 1080, and nothing of the heap.
- The same picture, px for px, on x86_64 and aarch64, given the same font.
- A change of dhancha's look does not reach abacus, but for the lists and the open boxes.
