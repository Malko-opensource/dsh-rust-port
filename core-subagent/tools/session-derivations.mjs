import ts from 'typescript';

export const derivationsPath='packages/session/session-persistence-sqlite/src/derivations.ts';
const id=s=>{if(!/^[a-z][A-Za-z0-9_]*$/.test(s))throw Error('invalid derivation identifier '+s);return s;};
const sqlId=s=>{if(!/^[a-z][a-z0-9_]*$/.test(s))throw Error('invalid derived SQL identifier '+s);return s;};
const quote=JSON.stringify;
const vector=items=>'&['+items.join(', ')+']';
const strings=items=>vector(items.map(v=>quote(v)));
const schemaName=s=>'SCHEMA_'+id(s).toUpperCase();

export function sessionDerivations(source) {
  const tree=ts.createSourceFile(derivationsPath,source.toString(),ts.ScriptTarget.Latest,true);
  const name=n=>n?.getText(tree);
  const call=(n,path)=>n&&ts.isCallExpression(n)&&name(n.expression)===path;
  const properties=n=>{if(!ts.isObjectLiteralExpression(n))throw Error('expected derivation object');return n.properties;};
  const literal=n=>{if(!ts.isStringLiteral(n))throw Error('expected derivation string');return n.text;};
  const array=n=>{if(!ts.isArrayLiteralExpression(n))throw Error('expected derivation array');return n.elements;};
  const list=n=>array(n).map(literal);
  const declarations=new Map(tree.statements.filter(ts.isVariableStatement).flatMap(s=>
    s.declarationList.declarations.map(d=>[name(d.name),d.initializer])));
  function fields(n) {
    if(!call(n,'z.object'))throw Error('unsupported derived schema');
    return vector(properties(n.arguments[0]).map(p=>{
      const key=id(name(p.name));
      let value=p.initializer??p.name;
      const optional=ts.isCallExpression(value)&&name(value.expression.name)==='optional'&&value.arguments.length===0;
      if(optional)value=value.expression.expression;
      let kind;
      if(declarations.has(name(value)))kind='Object('+schemaName(name(value))+')';
      else if(call(value,'z.object'))kind='Object('+fields(value)+')';
      else kind={'z.number().int()':'Integer','z.string()':'Text','z.boolean()':'Boolean'}[name(value)];
      if(!kind)throw Error('unsupported derivation field '+name(value));
      return 'Field('+quote(key)+', Kind::'+kind+', '+optional+')';
    }));
  }
  const fn=s=>tree.statements.find(n=>ts.isFunctionDeclaration(n)&&name(n.name)===s);
  const returned=body=>{if(body?.statements.length!==1||!ts.isReturnStatement(body.statements[0]))throw Error('unsupported derived return');return body.statements[0].expression;};
  const tokenArgs=array(returned(fn('tokens').body));
  const out=['// Generated from the pinned built-in Session derivations.'];
  for(const [key,value] of declarations)out.push('const '+schemaName(key)+': &[Field] = '+fields(value)+';');

  function lower(method) {
    const members=new Map();
    function val(n) {
      if(members.has(name(n)))return members.get(name(n));
      if(ts.isStringLiteral(n))return 'Value::Text('+quote(n.text)+'.to_owned())';
      if(ts.isNumericLiteral(n))return 'Value::Integer('+Number(n.text)+')';
      if(n.kind===ts.SyntaxKind.NullKeyword||name(n)==='undefined')return 'Value::Null';
      if(n.kind===ts.SyntaxKind.TrueKeyword)return 'Value::Integer(1)';
      if(n.kind===ts.SyntaxKind.FalseKeyword)return 'Value::Integer(0)';
      if(name(n)==='event.time')return 'Value::Integer(event.time)';
      if(name(n)==='event.type')return 'Value::Text(event.name.clone())';
      if(name(n)==='event.surfaceOp')return 'event.surface.clone().map_or(Value::Null,Value::Text)';
      if(name(n)==='event.sourceEventSeqs?.[0]')return 'event.first_source()';
      if(ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.QuestionQuestionToken&&n.right.kind===ts.SyntaxKind.NullKeyword)return val(n.left);
      if(ts.isConditionalExpression(n))return 'if '+condition(n.condition)+' { '+val(n.whenTrue)+' } else { '+val(n.whenFalse)+' }';
      const path=name(n).replaceAll('?.','.');
      for(const [symbol,prefix] of roots){
        if(path.startsWith(symbol+'.'))return 'data.get('+quote(prefix+path.slice(symbol.length+1))+')';
      }
      throw Error('unsupported derived value '+name(n));
    }
    const condition=n=>{
      if(!ts.isBinaryExpression(n)||n.operatorToken.kind!==ts.SyntaxKind.EqualsEqualsEqualsToken)throw Error('unsupported derived condition '+name(n));
      return val(n.left)+' == '+val(n.right);
    };
    let roots=new Map();
    function values(n) {
      const result=[];
      for(const e of array(n)) {
        if(ts.isSpreadElement(e)&&call(e.expression,'tokens')){
          const source=name(e.expression.arguments[0]);
          const root=[...roots].find(([s])=>source.startsWith(s+'.'));
          if(!root)throw Error('unsupported derived usage path');
          roots.set('value',root[1]+source.slice(root[0].length+1)+'.');
          result.push(...tokenArgs.map(val));roots.delete('value');
        }else result.push(val(e));
      }
      return 'Some(vec!['+result.join(', ')+'])';
    }
    function statements(nodes,indent) {
      const lines=[];
      for(const n of nodes) {
        if(ts.isIfStatement(n)){
          if(n.elseStatement)throw Error('unsupported derive else');
          if(ts.isBlock(n.thenStatement)){
            const outer=roots;roots=new Map(roots);
            lines.push(indent+'if '+condition(n.expression)+' {',...statements(n.thenStatement.statements,indent+'    '),indent+'}');
            roots=outer;
          }else if(!(ts.isPrefixUnaryExpression(n.expression)&&n.expression.operator===ts.SyntaxKind.ExclamationToken&&
            name(n.expression.operand).endsWith('.success')&&ts.isReturnStatement(n.thenStatement)&&name(n.thenStatement.expression)==='undefined'))
              throw Error('unsupported derived guard');
        }else if(ts.isVariableStatement(n)){
          for(const d of n.declarationList.declarations){
            const x=d.initializer;
            if(ts.isCallExpression(x)&&ts.isPropertyAccessExpression(x.expression)&&name(x.expression.name)==='safeParse'&&name(x.arguments[0])==='event.data'){
              const schema=name(x.expression.expression);
              if(!declarations.has(schema))throw Error('unknown derivation schema');
              roots.set(name(d.name)+'.data','');
              lines.push(indent+'let data = Parsed::read('+schemaName(schema)+', &event.data)?;');
            }else if(ts.isObjectBindingPattern(d.name)){
              for(const p of d.name.elements){const k=id(name(p.name));const root=[...roots].find(([s])=>name(x).startsWith(s+'.'));
                if(!root||p.propertyName)throw Error('unsupported derived binding');
                members.set(k,'data.get('+quote(root[1]+name(x).slice(root[0].length+1)+'.'+k)+')');}
            }else{const k=id(name(d.name));lines.push(indent+'let '+k+' = '+val(x)+';');members.set(k,k+'.clone()');}
          }
        }else if(ts.isReturnStatement(n)){
          const x=n.expression;
          if(ts.isConditionalExpression(x)&&name(x.condition).endsWith('.success')&&name(x.whenFalse)==='undefined')lines.push(indent+'return '+values(x.whenTrue)+';');
          else lines.push(indent+'return '+values(x)+';');
        }else throw Error('unsupported derive statement');
      }
      return lines;
    }
    return statements(method.body.statements,'    ');
  }

  const descriptors=[];
  for(const obj of array(returned(fn('builtinDerivations').body))){
    const items=new Map(properties(obj).map(p=>[name(p.name),p]));
    const prop=k=>items.get(k)?.initializer;
    const table=sqlId(literal(prop('name'))), version=prop('version');
    if(!ts.isNumericLiteral(version)||!Number.isSafeInteger(Number(version.text)))throw Error('invalid table version');
    const types=list(prop('types'));
    const columns=properties(prop('columns')).map(p=>{
      const k=sqlId(name(p.name)), t=literal(p.initializer);
      if(!/^(TEXT|INTEGER)( NOT NULL)?$/.test(t))throw Error('unsupported derived column');
      return [k,t];});
    const indexes=prop('indexes')?array(prop('indexes')).map(e=>list(e).map(sqlId)):[];
    const objects=[table,'session_'+table];
    const create=['CREATE TABLE '+table+' (segment_id INTEGER NOT NULL, seq INTEGER NOT NULL, '+columns.map(([k,t])=>k+' '+t).join(', ')+', PRIMARY KEY(segment_id, seq)) STRICT, WITHOUT ROWID;'];
    const drop=[];
    for(const index of indexes){const key=table+'_by_'+index.join('_');objects.push(key);
      create.push('CREATE INDEX '+key+' ON '+table+'('+index.join(', ')+');');drop.push('DROP INDEX IF EXISTS '+key+';');}
    create.push('CREATE VIEW session_'+table+' AS SELECT p.session_id, d.* FROM session_segments p JOIN '+table+' d ON d.segment_id = p.segment_id AND d.seq < p.end_seq;');
    const views=[];
    if(prop('views'))for(const v of properties(prop('views'))){const key=sqlId(name(v.name)), expr=returned(v.body);
      if(!ts.isGetAccessor(v)||!call(expr,'sql.text'))throw Error('unsupported derived view');
      const resource=literal(expr.arguments[0]);if(!/^derived\/[a-z0-9-]+$/.test(resource))throw Error('invalid view resource');
      const variant=resource.split(/[-/]/).map(v=>v[0].toUpperCase()+v.slice(1)).join('');
      views.push('('+quote(key)+',SqlFile::'+variant+')');objects.push(key);drop.unshift('DROP VIEW IF EXISTS '+key+';');
    }
    drop.splice(views.length,0,'DROP VIEW IF EXISTS session_'+table+';');drop.push('DROP TABLE IF EXISTS '+table+';');
    const insert='INSERT OR REPLACE INTO '+table+' VALUES ('+Array(2+columns.length).fill('?').join(', ')+')';
    descriptors.push('Table { name: '+quote(table)+', version: '+version.text+', types: '+strings(types)+', objects: '+strings(objects)+', create: '+quote(create.join('\n'))+', drop_sql: '+quote(drop.join('\n'))+', views: '+vector(views)+', insert: '+quote(insert)+', derive: '+table+' }');
    out.push('fn '+table+'(event:&Envelope)->Option<Vec<Value>> {',...lower(items.get('derive')),'}');
  }
  out.push('const TABLES: &[Table] = '+vector(descriptors)+';','');
  return out.join('\n');
}
