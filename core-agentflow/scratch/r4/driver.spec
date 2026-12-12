<<<<
    /// The unload close: stop every driver, disarm, then join the driver
    /// tasks (`Promise.allSettled(waits)`).
    async fn unload(self: Arc<Self>) {
====
    /// The unload close: stop every driver, disarm and cancel at once (the
    /// original's close runs synchronously up to its first `await`), then
    /// join the driver tasks (`Promise.allSettled(waits)`).
    fn unload(self: Arc<Self>) -> impl std::future::Future<Output = ()> + Send + 'static {
>>>>
<<<<
            runs.extend(run);
        }
        for wait in idle {
            wait.await;
        }
        for run in runs {
            let _ = run.await;
        }
        self.states.lock().unwrap().clear();
    }
====
            runs.extend(run);
        }
        async move {
        for wait in idle {
            wait.await;
        }
        for run in runs {
            let _ = run.await;
        }
        self.states.lock().unwrap().clear();
        }
    }
>>>>
<<<<
            // Upgraded when the disposer runs, before the fiber releases the
            // listeners that keep the driver alive.
            let driver = unload.upgrade();
            Box::pin(async move {
                if let Some(driver) = driver {
                    driver.unload().await;
                }
            }) as BoxFuture<'static, ()>
====
            // Runs when the disposer runs, before the fiber releases the
            // listeners that keep the driver alive; only the joins wait.
            let settle = unload.upgrade().map(Driver::unload);
            Box::pin(async move {
                if let Some(settle) = settle {
                    settle.await;
                }
            }) as BoxFuture<'static, ()>
>>>>
