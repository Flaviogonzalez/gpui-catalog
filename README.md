# gpui-catalog

Components, unstyled behavior, tokens and themes for [GPUI](https://github.com/zed-industries/gpui). They are installed with [gpui-registry](https://github.com/Flaviogonzalez/gpui-registry), which copies each folder to the `src` of the application. It does not depend on `gpui-kit`.

It requires the latest stable Rust, because GPUI follows it closely.

## Contents

- `components`: styled components.
- `headless`: the modules of `gpui-base` 1.1.0, with the behavior and without styles. It cannot depend on `styles`, `themes` or `components`.
- `styles`: theme tokens and `Root`, which must be the first view of each window.
- `themes`: palettes. `registry::init` activates the light one. To use another, activate it afterwards.
- `gallery`: application that shows the components, with their tests. It is not installed.

`cargo run -p gallery` opens the gallery, and its [code](gallery/src/main.rs) works as an example.

## In an existing application

The view of each window goes inside `Root`, which applies the background and text of the theme. `registry::init` is called before opening the first one:

```rust
use crate::styles::root::Root;

registry::init(cx);
cx.open_window(WindowOptions::default(), |window, cx| {
    let view = cx.new(|_| MyView);
    cx.new(|cx| Root::new(view, window, cx))
})
.detach_and_log_err(cx);
```

`MyView` is the view the application already has. In a new project, `gpui-registry init` writes this in `src/main.rs`.

## Colors

- `styles/colors` adds the colors of the theme to the style chain: `.bg_primary(cx)`, `.text_muted_foreground(cx)`, `.border_ring(cx)`. They take `cx` because the value comes from the active theme.
- `styles/palette` adds the Tailwind palette, the same in every theme: `.bg_red_500()`, `.text_slate_700()`, `.border_white()`. `red_500()` returns the color.

The methods come from the `ColorStyled` and `PaletteStyled` traits. Each color is one line in those files. A new token is also declared in `ColorTokens`, in `headless/theme_tokens.rs`, and in each theme.

## Adding an item

1. Create the file in the folder of its kind.
2. Declare it in the `mod.rs` of its folder, which the gallery uses. Files in a subfolder are declared in the `mod.rs` of that subfolder, which also goes in `files`.
3. Add its entry to [`catalog.toml`](catalog.toml). If it has `init`, that line starts with `crate::` and is also added to the [`registry.rs`](gallery/src/registry.rs) of the gallery.

`cargo test` checks that the files and `catalog.toml` match, and that `headless` does not depend on the styles. If step 2 is missing there is no warning, and the gallery does not compile that file. To try it in an application before pushing it, set this folder in its `gpui-registry.toml`.

## Limits

- There are two text states. `headless/text_input` is single-line, and `input` and `combobox` use it. `headless/input` has multiple lines, highlighting and completion, and `textarea`, `editor`, `number_input`, `color_picker` and `questionnaire` use it.
- `chart` shows a single series.
- The default texts are in English. Some have a method to change them, such as `placeholder`. The rest, such as the months of `calendar`, are changed in the copied file.
- The name for screen readers comes from the text passed as a child. When the child is another element, it is set with `accessibility_label`.

## Origin and license

Apache-2.0. The behavior and the tokens are copied and trimmed from [gpui-base](https://github.com/longbridge/gpui-kit) (Apache-2.0) and from the input example of GPUI (Apache-2.0). The palette and the `success`, `warning` and `info` colors are from gpui-component, in the gpui-base repository (Apache-2.0). `headless/modal_focus.rs` comes from [gpuicn](https://github.com/karyalabs/gpuicn) ([MIT](licenses/gpuicn-MIT)). Each copied file states its origin.
