use std::{num::NonZero, sync::Arc};

use softbuffer::{
    // Buffer, SoftBufferError,
    Surface as SoftSurface,
};
use vello_cpu::Pixmap;
use velona_renderer::window_handle::WindowHandle;
use winit_core::event_loop::OwnedDisplayHandle;

use imaging_vello_cpu::VelloCpuRenderer;

type InnerSurface = SoftSurface<OwnedDisplayHandle, Arc<dyn WindowHandle>>;

pub struct Surface {
    pub renderer: VelloCpuRenderer,
    pub inner_surface: InnerSurface,
    width: NonZero<u32>,
    height: NonZero<u32>,
    pub pix_buf: Pixmap,
    _d: (),
}

impl Surface {
    pub fn new(
        width: NonZero<u32>,
        height: NonZero<u32>,
        context: &softbuffer::Context<OwnedDisplayHandle>,
        window: Arc<dyn WindowHandle>,
    ) -> Self {
        let mut surface = InnerSurface::new(context, window).unwrap();
        if surface.supports_alpha_mode(softbuffer::AlphaMode::Ignored) {
            let _ = surface.configure(width, height, softbuffer::AlphaMode::Ignored);
        } else {
            let _ = surface.configure(width, height, softbuffer::AlphaMode::Opaque);
        }

        Self {
            renderer: VelloCpuRenderer::new(width.get() as _, height.get() as _),
            inner_surface: surface,
            pix_buf: Pixmap::new(width.get() as _, height.get() as _),
            width,
            height,
            _d: (),
        }
    }
    // pub fn next_sink(&mut self) -> Result<Buffer<'_>, SoftBufferError> {
    //     let buffer = self.inner_surface.next_buffer()?;
    //     if buffer.height() != self.height || buffer.width() != self.width {
    //         self.width = buffer.width();
    //         self.height = buffer.height();
    //         self.renderer
    //             .reset_and_resize(self.width.get() as _, self.height.get() as _);
    //     }
    //     Ok(buffer)
    // }
    fn sync_size(&mut self) {
        // self.pix_buf.resize(self.width.get(), self.height.get());
        // self.pix_buf.data.shrink_to_fit();
        self.renderer = VelloCpuRenderer::new(
            self.width.get().try_into().unwrap(),
            self.height.get().try_into().unwrap(),
        );
        self.pix_buf.resize(
            self.width.get().try_into().unwrap(),
            self.height.get().try_into().unwrap(),
        );
        self.configure_surface();
    }
    pub fn configure_surface(&mut self) {
        self.inner_surface.resize(self.width, self.height).unwrap()
    }

    pub fn set_size(&mut self, width: NonZero<u32>, height: NonZero<u32>) {
        self.height = height;
        self.width = width;
        self.sync_size();
    }

    /// Drop any realized mask artifacts cached by the renderer.
    ///
    /// The cache is renderer-scoped so unchanged masked subscenes can be reused across renders.
    /// Call this if you need to release memory aggressively or after changing assumptions that
    /// affect mask realization outside the recorded scene itself.
    pub fn clear_cached_masks(&mut self) {
        self.renderer.clear_cached_masks();
    }
    pub fn reset(&mut self) {
        self.clear_cached_masks();
        self.renderer.reset();
    }
}
