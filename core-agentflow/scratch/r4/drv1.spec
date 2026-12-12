<<<<
        assert_eq!((view.activation, view.rounds_started), ("disarmed", 0), "{}", trace(&events));
        assert_eq!(script.bodies.lock().unwrap().len(), 0, "{}", trace(&events));
    }

    /// Run `f` on its own thread and fail instead of hanging.
====
        assert_eq!((view.activation, view.rounds_started), ("disarmed", 0), "{}", trace(&events));
        assert_eq!(script.bodies.lock().unwrap().len(), 0, "{}", trace(&events));
        // Nothing was submitted at all (not queued and then retracted).
        let queued_round = events.iter().any(|event| {
            event["type"] == "agent/inbox/spliced"
                && event["data"]["inserted"].as_array().is_some_and(|inserted| inserted.iter().any(|message| message["source"]["kind"] == "goal"))
        });
        assert!(!queued_round, "{}", trace(&events));
    }

    /// Run `f` on its own thread and fail instead of hanging.
>>>>
