# Adds `..ToolOutcome::default()` to every ToolOutcome literal in the private fs copy.
import re
D='/Volumes/Backup/dsh-rust-port-checks/core-fs/private/plugins/fs/'
edits={
 'read_image.rs':[("            is_error: false,\n            meta: Some(meta),\n        })","            is_error: false,\n            meta: Some(meta),\n            ..ToolOutcome::default()\n        })")],
 'schema.rs':[("            is_error: true,\n            meta: None,\n        }\n    }","            is_error: true,\n            meta: None,\n            ..ToolOutcome::default()\n        }\n    }")],
 'search.rs':[("        is_error: false,\n        meta: Some(crate::plugins::fs::schema::js_json(meta)),\n    }","        is_error: false,\n        meta: Some(crate::plugins::fs::schema::js_json(meta)),\n        ..ToolOutcome::default()\n    }")],
 'tool_fs.rs':[("        is_error: false,\n        meta: Some(crate::plugins::fs::schema::js_json(meta)),\n    }","        is_error: false,\n        meta: Some(crate::plugins::fs::schema::js_json(meta)),\n        ..ToolOutcome::default()\n    }")],
 'str_replace.rs':[("            is_error: false,\n            meta: None,\n        })","            is_error: false,\n            meta: None,\n            ..ToolOutcome::default()\n        })")],
 'tests.rs':[('ToolOutcome { content: vec![json!({"type": "text", "text": "ok"})], is_error: false, meta: None }','ToolOutcome { content: vec![json!({"type": "text", "text": "ok"})], is_error: false, meta: None, ..crate::plugin_host::registries::tools::ToolOutcome::default() }')],
}
for f,es in edits.items():
    s=open(D+f).read()
    for old,new in es:
        assert s.count(old)==1,(f,s.count(old)); s=s.replace(old,new)
    open(D+f,'w').write(s); print('edited',f)
