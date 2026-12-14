// Generated from the pinned projection initializers, reducers and their local helpers.
#![allow(non_snake_case, unused_parens, unused_mut, unused_imports)]
use super::{insert, spread, Input, Js, Object};

pub(in crate::projection_cache) fn fold_title_init(_unused0: &Input) -> Result<Js, String> {
    Ok(Js::null())
}

pub(in crate::projection_cache) fn fold_title_apply(v_state: &Js, v_event: &Input) -> Result<Js, String> {
    Ok(if v_event.field("type")?.same(&Js::text("session/title")) {
        v_event.field("data")?.field("title")?
    } else {
        v_state.clone()
    })
}

pub(in crate::projection_cache) fn fold_agentPreset_init(v_header: &Input) -> Result<Js, String> {
    Ok({
        let left = v_header.field("agentPreset")?;
        if left.nullish() {
            Js::null()
        } else { left }
    })
}

pub(in crate::projection_cache) fn fold_agentPreset_apply(v_state: &Js, v_event: &Input) -> Result<Js, String> {
    Ok(if v_event.field("type")?.same(&Js::text("agent-preset/selected")) {
        v_event.field("data")?.field("agentPreset")?
    } else {
        v_state.clone()
    })
}

pub(in crate::projection_cache) fn fold_sessionListMetadata_init(_unused0: &Input) -> Result<Js, String> {
    Ok({
        let mut object = Object::default();
        insert(&mut object, "blank", Js::boolean(true));
        insert(&mut object, "lastPromptAt", Js::null());
        Js::object(object)
    })
}

pub(in crate::projection_cache) fn fold_sessionListMetadata_apply(v_state: &Js, v_event: &Input) -> Result<Js, String> {
    let v_blank = {
        let left = v_state.field("blank")?;
        if left.truthy() {
            Js::boolean(!v_event.field("type")?.same(&Js::text("turn/start")))
        } else { left }
    };
    let v_lastPromptAt = if (v_event.field("type")?.same(&Js::text("user/message")) && v_event.text_matches(&["data", "source", "kind"], "user")?) {
        v_event.field("time")?
    } else {
        v_state.field("lastPromptAt")?
    };
    return Ok(if (v_blank.same(&v_state.field("blank")?) && v_lastPromptAt.same(&v_state.field("lastPromptAt")?)) {
        v_state.clone()
    } else {
        {
            let mut object = Object::default();
            insert(&mut object, "blank", v_blank.clone());
            insert(&mut object, "lastPromptAt", v_lastPromptAt.clone());
            Js::object(object)
        }
    });
}

pub(in crate::projection_cache) fn fold_modelSelection_init(_unused0: &Input) -> Result<Js, String> {
    Ok({
        let mut object = Object::default();
        insert(&mut object, "lastUsed", Js::null());
        insert(&mut object, "pending", Js::null());
        Js::object(object)
    })
}

pub(in crate::projection_cache) fn fold_modelSelection_apply(v_state: &Js, v_event: &Input) -> Result<Js, String> {
    if v_event.field("type")?.same(&Js::text("model/selection")) {
        return Ok(if fold_modelSelection_sameModelSelection(&v_state.field("pending")?, &v_event.field("data")?)?.truthy() {
            v_state.clone()
        } else {
            {
                let mut object = Object::default();
                spread(&mut object, v_state.clone())?;
                insert(&mut object, "pending", v_event.field("data")?);
                Js::object(object)
            }
        });
    }
    if !v_event.field("type")?.same(&Js::text("request/header")) {
        return Ok(v_state.clone());
    }
    let v_lastUsed = fold_modelSelection_selectionOfHeader(&v_event.field("data")?.field("header")?)?;
    let v_pending = if fold_modelSelection_sameModelSelection(&v_state.field("pending")?, &v_lastUsed.clone())?.truthy() {
        Js::null()
    } else {
        v_state.field("pending")?
    };
    return Ok(if (fold_modelSelection_sameModelSelection(&v_state.field("lastUsed")?, &v_lastUsed.clone())?.truthy() && v_pending.same(&v_state.field("pending")?)) {
        v_state.clone()
    } else {
        {
            let mut object = Object::default();
            insert(&mut object, "lastUsed", v_lastUsed.clone());
            insert(&mut object, "pending", v_pending.clone());
            Js::object(object)
        }
    });
}

pub(in crate::projection_cache) fn fold_modelSelection_sameModelSelection(v_left: &Js, v_right: &Js) -> Result<Js, String> {
    return Ok({
        let left = Js::boolean(v_left.same(&v_right.clone()));
        if !left.truthy() {
            {
                let left = {
                    let left = {
                        let left = Js::boolean(!v_left.same(&Js::null()));
                        if left.truthy() {
                            Js::boolean(!v_right.same(&Js::null()))
                        } else { left }
                    };
                    if left.truthy() {
                        fold_modelSelection_sameRoute(&v_left.clone(), &v_right.clone())?
                    } else { left }
                };
                if left.truthy() {
                    Js::boolean(v_left.field("reasoningEffort")?.same(&v_right.field("reasoningEffort")?))
                } else { left }
            }
        } else { left }
    });
}

pub(in crate::projection_cache) fn fold_modelSelection_sameRoute(v_left: &Js, v_right: &Js) -> Result<Js, String> {
    return Ok({
        let left = Js::boolean(v_left.field("provider")?.same(&v_right.field("provider")?));
        if left.truthy() {
            Js::boolean(v_left.field("model")?.same(&v_right.field("model")?))
        } else { left }
    });
}

pub(in crate::projection_cache) fn fold_modelSelection_selectionOfHeader(arg0: &Js) -> Result<Js, String> {
    let v_config = arg0.field("config")?;
    let v_adapterDefaults = arg0.field("adapterDefaults")?;
    return Ok(fold_modelSelection_toSelection(&v_config.field("provider")?, &v_config.field("model")?, &if v_adapterDefaults.optional("reasoningEffort")?.same(&Js::boolean(true)) {
        Js::missing()
    } else {
        v_config.field("reasoningEffort")?
    })?);
}

pub(in crate::projection_cache) fn fold_modelSelection_toSelection(v_provider: &Js, v_model: &Js, v_reasoningEffort: &Js) -> Result<Js, String> {
    return Ok({
        let mut object = Object::default();
        insert(&mut object, "provider", v_provider.clone());
        insert(&mut object, "model", v_model.clone());
        spread(&mut object, if v_reasoningEffort.same(&Js::missing()) {
            Js::object(Object::default())
        } else {
            {
                let mut object = Object::default();
                insert(&mut object, "reasoningEffort", v_reasoningEffort.clone());
                Js::object(object)
            }
        })?;
        Js::object(object)
    });
}
