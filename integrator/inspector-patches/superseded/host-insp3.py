from make import patch
patch('runtime/src/plugin_host/fiber.rs',[
('''    pub fn state(&self) -> FiberState {''','''    /// Id of the fiber whose context created this one (`None` for the root fiber).
    pub fn parent_id(&self) -> Option<u64> {
        self.parent.as_ref().and_then(Weak::upgrade).map(|parent| parent.id)
    }

    pub fn state(&self) -> FiberState {'''),
('''            FiberState::Active if !satisfied => {
                self.unload();
                *self.state.lock().unwrap() = FiberState::Pending;
            }''','''            FiberState::Active if !satisfied => {
                self.unload();
                *self.state.lock().unwrap() = FiberState::Pending;
                root.fibers_changed();
            }'''),
('''        *self.state.lock().unwrap() = FiberState::Loading;
        let result''','''        *self.state.lock().unwrap() = FiberState::Loading;
        ctx.root.fibers_changed();
        let result'''),
('''                self.unload();
                *self.state.lock().unwrap() = FiberState::Failed;
            }
        }
    }''','''                self.unload();
                *self.state.lock().unwrap() = FiberState::Failed;
            }
        }
        ctx.root.fibers_changed();
    }'''),
('''        root.fibers
            .lock()
            .unwrap()
            .retain(|fiber| !Arc::ptr_eq(fiber, self));
    }''','''        root.fibers
            .lock()
            .unwrap()
            .retain(|fiber| !Arc::ptr_eq(fiber, self));
        root.fibers_changed();
    }'''),
],'06a-plugin-host-fiber.patch')
patch('runtime/src/plugin_host/context.rs',[
('''    pub(super) fn next_id(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed)
    }''','''    pub(super) fn next_id(&self) -> u64 {
        self.next.fetch_add(1, Ordering::Relaxed)
    }

    /// Inspector Cordis tree input: every registered plugin fiber and the fiber that created
    /// it (`None` for children of the root fiber).
    pub(super) fn fiber_records(&self) -> Vec<crate::experimental::inspector::FiberRecord> {
        self.fibers
            .lock()
            .unwrap()
            .iter()
            .map(|fiber| crate::experimental::inspector::FiberRecord {
                uid: fiber.id,
                parent: fiber.parent_id().filter(|id| *id != 0),
            })
            .collect()
    }

    /// A fiber was added, removed or changed status (the original observer's
    /// `internal/plugin` and `internal/status` events). A running inspector re-publishes the
    /// Host Cordis tree; without one this does nothing. Call without holding `fibers`.
    pub(super) fn fibers_changed(&self) {
        crate::experimental::inspector::fibers_changed(|| self.fiber_records());
    }'''),
('''        self.root.fibers.lock().unwrap().push(fiber.clone());
        let child = Arc::downgrade(&fiber);''','''        self.root.fibers.lock().unwrap().push(fiber.clone());
        self.root.fibers_changed();
        let child = Arc::downgrade(&fiber);'''),
('''    /// Report a non-fatal problem attributed to this fiber.
    pub fn warn(&self, message: impl std::fmt::Display) {
        eprintln!("dsh: [{}] {message}", self.fiber.label());
    }''','''    /// Report a non-fatal problem attributed to this fiber.
    pub fn warn(&self, message: impl std::fmt::Display) {
        let line = format!("[{}] {message}", self.fiber.label());
        eprintln!("dsh: {line}");
        // Inspector Host Console (no-op unless an inspector is running).
        crate::experimental::inspector::console::console_api(
            crate::experimental::inspector::console::ConsoleLevel::Warning,
            &[&line],
        );
    }

    /// The first Host Cordis tree for `InspectorHost::fibers` (later changes publish
    /// themselves through `Root::fibers_changed`).
    pub fn fiber_records(&self) -> Vec<crate::experimental::inspector::FiberRecord> {
        self.root.fiber_records()
    }'''),
],'06b-plugin-host-context.patch')
