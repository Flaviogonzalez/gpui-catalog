# gpui-catalog

Componentes, comportamiento sin estilos, tokens y temas para [GPUI](https://github.com/zed-industries/gpui). Se instalan con `gpui-registry`, que copia el código a la aplicación. No depende de `gpui-kit`.

Requiere el Rust estable más reciente, porque GPUI lo sigue de cerca.

## Contenido

- `components`: componentes con estilos.
- `headless`: comportamiento sin estilos (foco, teclado, accesibilidad, edición de texto). No puede depender de `styles`, `themes` ni `components`.
- `styles`: tokens del tema y `Root`, que tiene que ser la primera vista de cada ventana.
- `themes`: paletas. `ui::init` activa la clara; para usar otra, se la activa después.
- `gallery`: aplicación que muestra los componentes, con sus tests. No se instala.

`cargo run -p gallery` abre la galería, y su [código](gallery/src/main.rs) sirve de ejemplo.

## Agregar un ítem

1. Crear el archivo en la carpeta de su tipo.
2. Declararlo en el `mod.rs` de esa carpeta, que usa la galería.
3. Agregar su entrada en [`catalog.toml`](catalog.toml). Si tiene `init`, sumar esa línea al `init` de [`mod.rs`](mod.rs).

`cargo test` controla que los archivos y `catalog.toml` coincidan, y que `headless` no dependa de los estilos. Si falta el paso 2 no avisa, y la galería no compila ese archivo. Para probarlo en una aplicación antes de subirlo, se indica esta carpeta en su `gpui-registry.toml`.

## Límites

El input es de una sola línea y no ofrece el menú del clic derecho.

## Origen y licencia

Apache-2.0. El comportamiento y los tokens están copiados y recortados de [gpui-base](https://github.com/longbridge/gpui-kit) (Apache-2.0) y del ejemplo de input de GPUI (Apache-2.0). Una función de `focus.rs` viene de [gpuicn](https://github.com/karyalabs/gpuicn) ([MIT](licenses/gpuicn-MIT)). Cada archivo copiado indica su procedencia.
