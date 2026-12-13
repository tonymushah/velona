#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub enum Error {
    EventLoop(#[from] winit_core::error::EventLoopError),
    #[error("The `any_spawner::Executor` was already been set")]
    ExecutorAlreadyBeenSet,
    #[error("The vello render context is used somewhere")]
    RenderContextUsedSomewhere,
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub enum ClipboardError {
    Fetch(#[from] winit_core::error::FetchError),
    Transfer(#[from] winit_core::error::TransferError),
}
