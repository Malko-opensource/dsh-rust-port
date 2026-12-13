
        /// Ask 10: a disposed section's retirement reaches the Session that
        /// admitted it, once, through the agent loop's admission.
        #[tokio::test]
        async fn disposed_prompt_sections_retire_in_the_session_log() {
            use crate::plugin_host::registries::system_prompt::*;
            let host = host();
            let fiber = host
                .ctx
                .plugin(
                    package("@deepseek-ai/dsh-system-prompt"),
                    json!({"includeHarnessIdentity": false}),
                    Scope::default(),
                )
                .unwrap();
            assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
            let llm = host.ctx.get::<Llm>("llm").unwrap();
            let _adapter = llm
                .register_adapter(&host.ctx, vec!["turns".into()], Arc::new(Turns(Mutex::default())))
                .unwrap();
            let prompt = host.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
            let section = prompt
                .section_with(
                    &host.ctx,
                    PromptSection {
                        name: "plugin".into(),
                        order: 1.0,
                        text: Text::Static("Plugin instructions.".into()),
                        interpolate: true,
                    },
                    SectionLifecycle {
                        retirement: Some("Plugin instructions no longer apply.".into()),
                        ..SectionLifecycle::default()
                    },
                )
                .unwrap();
            let cwd = host._dir.path().to_string_lossy().into_owned();
            let agent = host.agents().create("r1", &cwd, "turns", "m").await.unwrap();
            agent.followup(reminder("one")).unwrap();
            agent.when_idle().await;
            section.dispose();
            for text in ["two", "three"] {
                agent.followup(reminder(text)).unwrap();
                agent.when_idle().await;
            }
            let plugin: Vec<Value> = agent
                .session()
                .logical_events()
                .unwrap()
                .iter()
                .map(|text| serde_json::from_str::<Value>(text).unwrap())
                .filter(|event| event["type"] == "system/message")
                .flat_map(|event| {
                    let message = &event["data"]["message"];
                    let content = message["content"].clone();
                    message["source"]["sections"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|section| section["name"] == "plugin")
                        .map(move |section| {
                            let index = section["contentIndex"]
                                .as_u64()
                                .or_else(|| section["noticeIndex"][0].as_u64())
                                .unwrap() as usize;
                            json!([section["state"], content[index]["text"]])
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            assert_eq!(
                plugin,
                [
                    json!(["active", "Plugin instructions."]),
                    json!(["retired", "Plugin instructions no longer apply."])
                ]
            );
        }
