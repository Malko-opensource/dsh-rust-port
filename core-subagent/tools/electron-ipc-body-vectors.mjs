// Test-only. Cargo runs the compiled production functions directly from the
// desktop crate. No test dispatcher or comparison command exists in the app.
export function rustOracleTest(bodies) {
  const lines=[
    '#[cfg(test)]','mod source_vectors {','    use super::*;',
    '    use serde_json::json;','    #[test]','    fn original_vectors() {',
    '        let Some(path) = std::env::var_os("DSH_IPC_BODY_VECTORS") else { return; };',
    '        let fixture: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();',
  ];
  for(const row of bodies){
    const rounding=row.terminal==='numeric-normalization';
    const argv=row.arguments.map((arg,i)=>rounding?'f64::from_bits(u64::from_str_radix(args['+i+'].as_str().unwrap(), 16).unwrap())':
      'args.get("'+arg.index+'")');
    const call='super::'+row.function+'('+argv.join(', ')+')';
    let outcome;
    if(rounding)outcome='{ let number = '+call+'; if number.is_nan() { json!("nan") } else { json!(format!("{:016x}", number.to_bits())) } }';
    else if(row.terminal==='throw'||row.narrowed)outcome='match '+call+' { Ok('+(row.narrowed?'value':'()')+') => json!({"continued": '+
      (row.narrowed?'value':'true')+'}), Err(value) => json!({'+JSON.stringify(row.terminal==='throw'?'thrown':'returned')+': value}) }';
    else if(row.terminal==='return-json')outcome='match '+call+' { Some(value) => json!({"returned":value}), None => json!({"continued":true}) }';
    else outcome='if '+call+' { json!({"returnedUndefined":true}) } else { json!({"continued":true}) }';
    lines.push('        for (i, case) in fixture["'+row.function+'"].as_array().unwrap().iter().enumerate() {',
      '            let args = &case["args"];','            let actual = '+outcome+';',
      '            assert_eq!(actual, case["expected"], "'+row.function+' case {i}");','        }');
  }
  return [...lines,'    }','}'].join('\n');
}
