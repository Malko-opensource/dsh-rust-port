import ts from 'typescript';

// Follow unambiguous reexports to a retained browser module. Only a named,
// immutable primitive can be imported without recreating its original owner.
export function uiScalarLinks(sources,retained,resolve) {
  const tables=new Map();
  function table(path) {
    if (tables.has(path)) return tables.get(path);
    if (!sources.has(path)) return;
    const file=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    if (file.parseDiagnostics.length) return;
    const names=new Map(),stars=[];
    const add=(name,value)=>names.set(name,names.has(name)?undefined:value);
    const blockPattern=pattern=>{
      if (ts.isIdentifier(pattern)) add(pattern.text);
      else for (const part of pattern.elements) if (ts.isBindingElement(part)) blockPattern(part.name);
    };
    for (const stmt of file.statements) {
      if (ts.isExportDeclaration(stmt)) {
        if (stmt.isTypeOnly) continue;
        const source=stmt.moduleSpecifier && !stmt.attributes && resolve(path,stmt.moduleSpecifier.text);
        if (!stmt.exportClause) stars.push(source);
        else if (ts.isNamedExports(stmt.exportClause)) for (const item of stmt.exportClause.elements) {
          if (!item.isTypeOnly) add(item.name.text,source && {source,name:(item.propertyName ?? item.name).text});
        }
        else add(stmt.exportClause.name.text);
      } else if (stmt.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)) {
        if (ts.isVariableStatement(stmt)) {
          for (const d of stmt.declarationList.declarations) {
            if (!ts.isIdentifier(d.name)) { blockPattern(d.name); continue; }
            const init=d.initializer;
            const primitive=init && (ts.isStringLiteralLike(init) || ts.isNumericLiteral(init)
              || init.kind===ts.SyntaxKind.TrueKeyword || init.kind===ts.SyntaxKind.FalseKeyword);
            const constant=(stmt.declarationList.flags & ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const;
            add(d.name.text,primitive && constant && {target:retained.get(path),name:d.name.text});
          }
        } else if (stmt.name) add(stmt.name.text);
      }
    }
    const result={names,stars};
    tables.set(path,result);
    return result;
  }
  return (parent,spec,name)=>{
    let path=resolve(parent,spec), id=name;
    const seen=new Set();
    while (path && !seen.has(path+'\0'+id)) {
      seen.add(path+'\0'+id);
      const t=table(path);
      if (!t) return;
      if (!t.names.has(id)) {
        if (id==='default' || t.stars.length!==1) return;
        path=t.stars[0];
        continue;
      }
      const dest=t.names.get(id);
      if (!dest) return;
      if (dest.target) return dest.name===name ? dest.target : undefined;
      path=dest.source;
      id=dest.name;
    }
  };
}
