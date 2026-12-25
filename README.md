# gpui-catalog

Componentes, comportamiento sin estilos, tokens y temas para [GPUI](https://github.com/zed-industries/gpui). Se instalan con `gpui-registry`, que copia cada carpeta a `src` de la aplicación. No depende de `gpui-kit`.

Requiere el Rust estable más reciente, porque GPUI lo sigue de cerca.

## Contenido

- `components`: componentes con estilos.
- `headless`: los módulos de `gpui-base` 1.1.0, con el comportamiento y sin estilos. No puede depender de `styles`, `themes` ni `components`.
- `styles`: tokens del tema y `Root`, que tiene que ser la primera vista de cada ventana.
- `themes`: paletas. `registry::init` activa la clara; para usar otra, se la activa después.
- `gallery`: aplicación que muestra los componentes, con sus tests. No se instala.

`cargo run -p gallery` abre la galería, y su [código](gallery/src/main.rs) sirve de ejemplo.

## En una aplicación existente

La vista de cada ventana va dentro de `Root`, que aplica el fondo y el texto del tema. `registry::init` se llama antes de abrir la primera:

```rust
use crate::styles::root::Root;

registry::init(cx);
cx.open_window(WindowOptions::default(), |window, cx| {
    let view = cx.new(|_| MyView);
    cx.new(|cx| Root::new(view, window, cx))
})
.detach_and_log_err(cx);
```

`MyView` es la vista que ya tiene la aplicación. En un proyecto nuevo, `gpui-registry init` ya deja esto en `src/main.rs`.

## Colores

- `styles/colors` agrega los colores del tema a la cadena de estilos: `.bg_primary(cx)`, `.text_muted_foreground(cx)`, `.border_ring(cx)`. Piden `cx` porque el valor sale del tema activo.
- `styles/palette` agrega la paleta de Tailwind, igual en todos los temas: `.bg_red_500()`, `.text_slate_700()`, `.border_white()`. `red_500()` devuelve el color.

Los métodos vienen de los traits `ColorStyled` y `PaletteStyled`. Cada color es una línea de esos archivos. Un token nuevo se declara también en `ColorTokens`, de `headless/theme_tokens.rs`, y en cada tema.

## Agregar un ítem

1. Crear el archivo en la carpeta de su tipo.
2. Declararlo en el `mod.rs` de su carpeta, que usa la galería. Los archivos de una subcarpeta se declaran en el `mod.rs` de ella, que también va en `files`.
3. Agregar su entrada en [`catalog.toml`](catalog.toml). Si tiene `init`, esa línea empieza con `crate::` y se suma también a [`registry.rs`](gallery/src/registry.rs), de la galería.

`cargo test` controla que los archivos y `catalog.toml` coincidan, y que `headless` no dependa de los estilos. Si falta el paso 2 no avisa, y la galería no compila ese archivo. Para probarlo en una aplicación antes de subirlo, se indica esta carpeta en su `gpui-registry.toml`.

## Límites

- Hay dos estados de texto. `headless/text_input` es de una sola línea y lo usan `input` y `combobox`. `headless/input` tiene varias líneas, resaltado y autocompletado, y lo usan `textarea`, `editor`, `number_input`, `color_picker` y `questionnaire`.
- `chart` muestra una sola serie.
- Los textos por defecto están en español.
- El nombre para lectores de pantalla sale del texto que se pasa como hijo. Cuando el hijo es otro elemento, se indica con `accessibility_label`.

## Origen y licencia

Apache-2.0. El comportamiento y los tokens están copiados y recortados de [gpui-base](https://github.com/longbridge/gpui-kit) (Apache-2.0) y del ejemplo de input de GPUI (Apache-2.0). La paleta y los colores de `success`, `warning` e `info` son de gpui-component, del repositorio de gpui-base (Apache-2.0). `headless/modal_focus.rs` viene de [gpuicn](https://github.com/karyalabs/gpuicn) ([MIT](licenses/gpuicn-MIT)). Cada archivo copiado indica su procedencia.
