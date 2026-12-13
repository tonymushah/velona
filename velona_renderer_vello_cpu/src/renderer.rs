use std::{future::ready, num::NonZero, sync::Arc};

use imaging::{ImageRenderer, RenderSource};
use softbuffer::Context;
// use vello_common::fearless_simd;
use velona_renderer::{WindowRenderer, window_handle::WindowHandle};
use winit_core::event_loop::OwnedDisplayHandle;

use crate::surface::Surface;

#[allow(clippy::large_enum_variant)]
enum RenderState {
    Suspended,
    Active(Surface),
}

pub struct VelloSoftbufferRenderer {
    render_state: RenderState,
    window_handle: Option<Arc<dyn WindowHandle>>,
    context: Arc<Context<OwnedDisplayHandle>>,
}

impl VelloSoftbufferRenderer {
    pub fn new(context: Arc<Context<OwnedDisplayHandle>>) -> Self {
        Self {
            render_state: RenderState::Suspended,
            window_handle: None,
            context,
        }
    }
}

impl WindowRenderer for VelloSoftbufferRenderer {
    fn resume(
        &mut self,
        window: Arc<dyn WindowHandle>,
        width: u32,
        height: u32,
    ) -> std::pin::Pin<Box<dyn Future<Output = ()>>> {
        let ready = Box::pin(ready(()));
        // Each `resume` must be preceded by `suspend` (or be the first call after
        // construction). Calling while `Pending` or `Active` is a state-machine bug
        // in the embedder: it would orphan the in-flight init's `WGPUContext` and
        // pay for a fresh adapter+device init on the fallback path below.
        if !matches!(self.render_state, RenderState::Suspended) {
            // #[cfg(feature = "tracing")]
            // tracing::warn!("WindowRenderer::resume called from non-Suspended state");
            return ready;
        }

        self.window_handle = Some(window.clone());
        let surface = Surface::new(
            NonZero::new(width).expect("Cannot have a zero width"),
            NonZero::new(height).expect("Cannot have a zero height"),
            &self.context,
            window,
        );
        self.render_state = RenderState::Active(surface);
        ready
    }

    fn complete_resume(&mut self) -> bool {
        true
    }

    fn suspend(&mut self) {
        self.render_state = RenderState::Suspended
    }

    fn is_active(&self) -> bool {
        matches!(self.render_state, RenderState::Active(_))
    }

    fn set_size(&mut self, width: u32, height: u32) {
        if let RenderState::Active(active) = &mut self.render_state {
            active.set_size(
                NonZero::new(width).expect("Cannot have a zero width"),
                NonZero::new(height).expect("Cannot have a zero heigth"),
            );
        };
    }

    fn render(&mut self, mut source: impl RenderSource) {
        if let RenderState::Active(active) = &mut self.render_state {
            // active.configure_surface();
            let mut buffer = active.inner_surface.next_buffer().unwrap();
            // buffer.data_u8().fill(0);

            active
                .renderer
                .render_source_into(
                    &mut source,
                    imaging::ImageBufferTarget {
                        width: active.pix_buf.width().into(),
                        height: active.pix_buf.height().into(),
                        bytes_per_row: active.pix_buf.width() as usize * 4,
                        data: active.pix_buf.data_as_u8_slice_mut(),
                        format: imaging::ImageBufferFormat::Rgba8Unorm,
                    },
                )
                .unwrap();

            for (x, y, pixel) in buffer.pixels_iter() {
                let idx = active.pix_buf.width() as usize * y as usize + x as usize;
                if let Some(pix) = active.pix_buf.data().get(idx) {
                    pixel.a = pix.a;
                    pixel.b = pix.b;
                    pixel.g = pix.g;
                    pixel.r = pix.r;
                } else {
                    *pixel = softbuffer::Pixel::default()
                }
            }

            buffer.present().unwrap();

            // 5. reset buffer
            active.reset();
            // assert_eq!(active.pix_buf.capacity(), active.pix_buf.data().len());
        };
    }
    fn on_memory_warning(&mut self) {
        if let RenderState::Active(active) = &mut self.render_state {
            active.clear_cached_masks();
        }
    }
}
