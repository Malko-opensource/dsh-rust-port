# Adds `..ToolOutcome::default()` to every ToolOutcome literal in the private fs copy.
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import re
D=f'{FACTORY}/dsh-rust-port-checks/core-fs/private/plugins/fs/'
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
