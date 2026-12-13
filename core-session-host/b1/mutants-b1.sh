#!/bin/sh
M=$(dirname "$0")/mutate-b1.sh; T=plugins::session_host
sh $M routes.rs 's/Ok\(_\) => self\.list_on_host\(\)\.await\.and_then\(success\),/Ok(_) => { let host = self.clone(); crate::offthread::blocking(move || host.list()).await.and_then(success) }/' $T::live_tests::session_routes
sh $M routes.rs 's/Ok\(request\) => self\.page_on_host\(&request\)\.await\.and_then/Ok(request) => { let host = self.clone(); crate::offthread::blocking(move || host.page(&request)).await }.and_then/' $T::live_tests::session_routes
sh $M routes.rs 's/Ok\(request\) => self\.projections_on_host\(&request\)\.await\.and_then/Ok(request) => { let host = self.clone(); crate::offthread::blocking(move || host.projections(&request)).await }.and_then/' $T::live_tests::session_routes
sh $M search.rs 's/let live = super::session_query::LiveInput\(Some\(Arc::new\(match &self\.live \{/let _unused = super::session_query::LiveInput(Some(Arc::new(match &self.live {/; s/move \|\| collect\(provider\.as_ref\(\), visible\(headers\), &query, &live, &job_cancel\)/move || collect(provider.as_ref(), visible(headers), &query, &super::session_query::LiveInput::default(), &job_cancel)/' $T::live_tests::session_routes
sh $M events.rs 's/for \(event, args\) in host\.remote_events\(&signal\) \{/let reader = host.clone(); for (event, args) in crate::offthread::blocking(move || reader.remote_events(&signal)).await {/' $T::live_tests::session_routes
sh $M session_query/observe.rs 's/let read = host\.observe_session_on_host\(&id\);/let read = crate::offthread::blocking(move || host.observe_session_now(\&id));/' $T::live_tests::session_routes
sh $M search.rs 's/if after == before \{/if true {/' $T::live_tests::a_search_retries
sh $M session_query/mod.rs 's/            live: None,\n            instance: self\.instance\.clone\(\),/            live: self.live.clone(),\n            instance: self.instance.clone(),/' $T::live_tests::a_detached
