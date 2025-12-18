use gpui::{App, AppContext, Global, Task};
use tokio::task::JoinError;

pub struct Runtime {
    inner: tokio::runtime::Runtime,
}

impl Global for Runtime {}

impl Runtime {
    fn new() -> Self {
        let inner = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to initialize Tokio");
        Self { inner }
    }

    pub fn init(cx: &mut App) {
        cx.set_global(Self::new());
    }

    pub fn spawn<C, Fut, R>(cx: &C, f: Fut) -> C::Result<Task<Result<R, JoinError>>>
    where
        C: AppContext,
        Fut: Future<Output = R> + Send + 'static,
        R: Send + 'static,
    {
        cx.read_global(|runtime: &Runtime, cx| {
            let join_handle = runtime.inner.spawn(f);
            cx.background_spawn(async move { join_handle.await })
        })
    }
}
