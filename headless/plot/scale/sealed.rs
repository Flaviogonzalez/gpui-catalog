// Copiado de gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) y recortado.
/// Keeps [`PlotValue`](super::PlotValue) closed to the types it lists.
pub trait Sealed {}

impl Sealed for f32 {}
impl Sealed for f64 {}
