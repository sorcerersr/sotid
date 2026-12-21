mod cosmic_text_system;
// Declared before wgpu_atlas/wgpu_renderer so their `#[macro_use]` scope includes
// `skip_if_no_adapter!`; reordering these mod lines breaks the test modules' compilation.
#[macro_use]
mod wgpu_context;
mod wgpu_atlas;
mod wgpu_renderer;

pub use cosmic_text_system::*;
pub use wgpu;
pub use wgpu_atlas::*;
pub use wgpu_context::*;
#[cfg(all(any(test, feature = "bench-support", feature = "test-support")))]
pub use wgpu_renderer::WgpuHeadlessRenderer;
pub use wgpu_renderer::{GpuContext, WgpuRenderer, WgpuSurfaceConfig};
