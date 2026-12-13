MUTANTS=[
 ('m1-own-only','plugins/action_cards/mod.rs','            fiber = current.parent();','            fiber = None; let _ = current;','action_cards'),
 ('m2-parent-none','plugin_host/fiber.rs','        self.parent.as_ref().and_then(Weak::upgrade)\n    }\n\n    /// Ids','        None\n    }\n\n    /// Ids','action_cards'),
 ('m3-ignore-drain','plugins/action_cards/mod.rs','        *self.closing.lock().unwrap()\n    }','        false\n    }','action_cards'),
]
