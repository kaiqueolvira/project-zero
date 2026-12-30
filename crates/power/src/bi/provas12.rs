//! Funções INFO: o modelo descrito em tabelas, conferido contra o que o próprio relatório tem.
use super::{testes::base, *};
fn r(mut x: Value) -> Value { x["relatorio"] = json!("R"); x }
fn q(c: &Ctx, x: &str) -> std::result::Result<Vec<Value>, String> { avaliar_dax(c, &r(json!({"consulta": format!("EVALUATE {x}")}))).map(|v| lista(&v, "linhas").to_vec()).map_err(|e| format!("{e:#}")) }
/// Linhas como objetos, pelo nome da coluna.
fn ob(c: &Ctx, x: &str) -> Vec<Value> { let v = avaliar_dax(c, &r(json!({"consulta": format!("EVALUATE {x}")}))).unwrap_or_else(|e| panic!("{x}: {e:#}")); let cs: Vec<String> = lista(&v, "colunas").iter().map(|k| { let k = if k.is_string() { k.as_str().unwrap() } else { txt(k, "nome") }; k.trim_start_matches('[').trim_end_matches(']').to_owned() }).collect(); lista(&v, "linhas").iter().map(|l| Value::Object(cs.iter().cloned().zip(l.as_array().unwrap().iter().cloned()).collect())).collect() }
fn acha<'a>(l: &'a [Value], k: &str, v: &str) -> &'a Value { l.iter().find(|x| txt(x, k) == v).unwrap_or_else(|| panic!("sem {k}={v} em {l:?}")) }
fn cheio() -> (Ctx, std::path::PathBuf) {
    let (c, d) = base();
    campo_config(&c, &r(json!({"tabela": "Vendas", "coluna": "Qtd", "oculta": true, "agregacao": "media", "formato": "0", "descricao": "Itens", "pasta": "Base", "sinonimos": "itens, unidades"}))).unwrap();
    campo_config(&c, &r(json!({"tabela": "Cal", "tabela_de_datas": "Date", "descricao": "Datas"}))).unwrap(); campo_config(&c, &r(json!({"tabela": "Produtos", "coluna": "Produto", "ordenar_por": "Categoria"}))).unwrap();
    objetos::hierarquia_salvar(&c, &r(json!({"tabela": "Produtos", "nome": "H", "niveis": ["Categoria", "Produto"]}))).unwrap();
    objetos::funcao_salvar(&c, &r(json!({"nome": "F.Dobro", "formula": "(a : SCALAR) => a * 2", "descricao": "Dobra"}))).unwrap();
    coluna_calculada(&c, "Vendas", "Dobro", "F.Dobro(Vendas[Valor])"); medida_salvar(&c, &r(json!({"tabela": "Vendas", "nome": "Média", "formula": "DIVIDE([Total], COUNTROWS(Vendas))", "formato": "#,##0.00", "pasta": "Contas", "descricao": "Por venda", "formato_dax": "\"0.0\"", "detalhe": "SELECTCOLUMNS(Vendas, \"P\", Vendas[Produto])"}))).unwrap();
    objetos::papel_salvar(&c, &r(json!({"nome": "SoA", "tabelas": {"Produtos": "[Categoria] = \"A\""}, "objetos": {"Vendas[Qtd]": "nenhum"}}))).unwrap();
    objetos::grupo_salvar(&c, &r(json!({"nome": "Tempo", "coluna": "Item", "precedencia": 5, "itens": [{"nome": "Atual", "formula": "SELECTEDMEASURE()"}, {"nome": "Dobrado", "formula": "SELECTEDMEASURE() * 2", "formato": "\"0\""}]}))).unwrap(); (c, d)
}
fn coluna_calculada(c: &Ctx, t: &str, n: &str, f: &str) { Loja::new(c).editar("R", |d| { arr(d, "colunas").push(json!({"tabela": t, "nome": n, "formula": f})); Ok(()) }).unwrap(); }

#[test]
fn info_todas_respondem_com_o_esquema() {
    let (c, _d) = cheio(); let vazias = ["ALTERNATEOFDEFINITIONS", "CALENDARCOLUMNGROUPS", "CALENDARCOLUMNREFERENCES", "CALENDARS", "CHANGEDPROPERTIES", "DATACOVERAGEDEFINITIONS", "DELTATABLEMETADATASTORAGES", "EXCLUDEDARTIFACTS", "EXPRESSIONS", "EXTENDEDPROPERTIES", "GROUPBYCOLUMNS", "KPIS", "OBJECTTRANSLATIONS", "PARQUETFILESTORAGES", "PERSPECTIVECOLUMNS", "PERSPECTIVEHIERARCHIES", "PERSPECTIVEMEASURES", "PERSPECTIVES", "PERSPECTIVETABLES", "QUERYGROUPS", "REFRESHPOLICIES", "RELATEDCOLUMNDETAILS", "ROLEMEMBERSHIPS", "STORAGEFILES"];
    let ns: Vec<&str> = dax::info::nomes().collect(); assert_eq!(ns.len(), 72); let mut ruim = vec![];
    for n in ns { match avaliar_dax(&c, &r(json!({"consulta": format!("EVALUATE {n}()")}))) {
        Err(e) => ruim.push(format!("{n}: {e:#}")),
        Ok(v) => { let k = dax::info::colunas(n).unwrap(); if lista(&v, "colunas").len() != k.len() { ruim.push(format!("{n}: {} colunas em vez de {}", lista(&v, "colunas").len(), k.len())) } let l = lista(&v, "linhas"); if l.is_empty() != vazias.contains(&&n[5..]) { ruim.push(format!("{n}: {} linhas", l.len())) }
            // o identificador não se repete
            if k[0] == "ID" { let ids: std::collections::HashSet<String> = l.iter().map(|x| x[0].to_string()).collect(); if ids.len() != l.len() { ruim.push(format!("{n}: ID repetido")) } } }
    } }
    assert!(ruim.is_empty(), "\n{}", ruim.join("\n"));
}
#[test]
fn info_conta_o_modelo() {
    let (c, _d) = cheio();
    let t = ob(&c, "INFO.VIEW.TABLES()"); let mut n: Vec<&str> = t.iter().map(|x| txt(x, "Name")).collect(); n.sort(); assert_eq!(n, ["Cal", "Produtos", "Tempo", "Vendas"]); let cal = acha(&t, "Name", "Cal"); assert_eq!((txt(cal, "DataCategory"), txt(cal, "Description"), txt(cal, "StorageMode")), ("Time", "Datas", "Import")); assert!(txt(cal, "Expression").contains("CALENDARAUTO")); assert_eq!(acha(&t, "Name", "Tempo")["CalculationGroupPrecedence"], 5);
    let k = ob(&c, "FILTER(INFO.VIEW.COLUMNS(), [Table] = \"Vendas\")"); assert_eq!(k.len(), 5, "{k:?}"); let q1 = acha(&k, "Name", "Qtd"); assert_eq!((txt(q1, "SummarizeBy"), txt(q1, "Description"), txt(q1, "DisplayFolder"), txt(q1, "FormatString"), txt(q1, "Type")), ("Average", "Itens", "Base", "0", "Data")); assert_eq!(q1["IsHidden"], true); assert_eq!(q1["IsUnique"], false); let d = acha(&k, "Name", "Dobro"); assert_eq!((txt(d, "Type"), txt(d, "Expression")), ("Calculated", "F.Dobro(Vendas[Valor])"));
    let k = ob(&c, "INFO.VIEW.COLUMNS()"); let mes = k.iter().find(|x| txt(x, "Table") == "Produtos" && txt(x, "Name") == "Produto").unwrap(); assert_eq!(txt(mes, "SortByColumn"), "Categoria"); let dt = k.iter().find(|x| txt(x, "Table") == "Cal" && txt(x, "Name") == "Date").unwrap(); assert_eq!((dt["IsKey"].clone(), dt["IsUnique"].clone(), txt(dt, "Type")), (json!(true), json!(true), "CalculatedTableColumn"));
    let m = ob(&c, "INFO.VIEW.MEASURES()"); assert_eq!(m.len(), 3); let x = acha(&m, "Name", "Média"); assert_eq!((txt(x, "Table"), txt(x, "FormatString"), txt(x, "DisplayFolder"), txt(x, "Description"), txt(x, "State"), txt(x, "FormatStringDefinition")), ("Vendas", "#,##0.00", "Contas", "Por venda", "Ready", "\"0.0\""));
    let l = ob(&c, "INFO.VIEW.RELATIONSHIPS()"); assert_eq!(l.len(), 2); let x = acha(&l, "ToTable", "Cal"); assert_eq!((txt(x, "FromTable"), txt(x, "FromColumn"), txt(x, "FromCardinality"), txt(x, "ToTable"), txt(x, "ToCardinality"), txt(x, "CrossFilteringBehavior")), ("Vendas", "Data", "Many", "Cal", "One", "OneDirection"));
    // os números ligam uma tabela à outra
    let j = q(&c, "SELECTCOLUMNS(FILTER(CROSSJOIN(SELECTCOLUMNS(INFO.COLUMNS(), \"t\", [TableID], \"c\", [ExplicitName]), SELECTCOLUMNS(INFO.TABLES(), \"i\", [ID], \"n\", [Name])), [t] = [i] && [c] = \"Categoria\"), \"x\", [n] & \".\" & [c])").unwrap(); assert_eq!(j, [json!(["Produtos.Categoria"])]);
    let h = ob(&c, "INFO.HIERARCHIES()"); let hid = acha(&h, "Name", "H")["ID"].clone(); let nv: Vec<String> = ob(&c, "INFO.LEVELS()").iter().filter(|x| x["HierarchyID"] == hid).map(|x| txt(x, "Name").to_owned()).collect(); assert_eq!(nv, ["Categoria", "Produto"]); assert!(ob(&c, "INFO.VARIATIONS()").iter().all(|v| h.iter().any(|x| x["ID"] == v["DefaultHierarchyID"])));
    assert_eq!(ob(&c, "INFO.ROLES()")[0]["Name"], "SoA"); let p = ob(&c, "INFO.TABLEPERMISSIONS()"); assert!(p.iter().any(|x| x["FilterExpression"] == "[Categoria] = \"A\"")); assert_eq!(ob(&c, "INFO.COLUMNPERMISSIONS()").len(), 1);
    let i = ob(&c, "INFO.CALCULATIONITEMS()"); assert_eq!(i.iter().map(|x| txt(x, "Name")).collect::<Vec<_>>(), ["Atual", "Dobrado"]); assert_eq!(ob(&c, "INFO.USERDEFINEDFUNCTIONS()")[0]["Description"], "Dobra"); assert_eq!(ob(&c, "INFO.FORMATSTRINGDEFINITIONS()").len(), 2); assert_eq!(ob(&c, "INFO.DETAILROWSDEFINITIONS()").len(), 1);
    assert!(txt(&ob(&c, "INFO.LINGUISTICMETADATA()")[0], "Content").contains("unidades")); assert!(txt(&ob(&c, "INFO.CSDLMETADATA()")[0], "METADATA").contains("<Property Name=\"Categoria\" Type=\"String\"/>")); assert!(ob(&c, "INFO.FUNCTIONS()").iter().any(|x| x["FUNCTION_NAME"] == "SUMX"));
    assert!(txt(acha(&ob(&c, "INFO.PARTITIONS()"), "Name", "Cal"), "QueryDefinition").contains("CALENDARAUTO")); assert_eq!(ob(&c, "INFO.MODEL()")[0]["DiscourageImplicitMeasures"], true);
}
#[test]
fn info_armazenamento_dependencias_e_filtros() {
    let (c, _d) = cheio();
    let s = ob(&c, "INFO.STORAGETABLES()"); assert_eq!(acha(&s, "Dimension_Name", "Vendas")["Rows_Count"], 6); let k = ob(&c, "INFO.STORAGETABLECOLUMNS()"); let p = k.iter().find(|x| txt(x, "DIMENSION_NAME") == "Vendas" && txt(x, "ATTRIBUTE_NAME") == "Produto").unwrap(); assert_eq!(p["DATATYPE"], "DBTYPE_WSTR"); assert!(p["DICTIONARY_SIZE"].as_f64().unwrap() > 0.0);
    let a = ob(&c, "INFO.ATTRIBUTEHIERARCHYSTORAGES()"); assert!(a.iter().any(|x| x["MinValue"] == "P1" && x["MaxValue"] == "P9" && x["DistinctDataCount"] == 4 && x["StringValueMaxLength"] == 2), "{a:?}"); assert!(ob(&c, "INFO.COLUMNSTORAGES()").iter().any(|x| x["Statistics_RowCount"] == 6 && x["Statistics_RLERuns"] == 6));
    // quem cita quem
    let d = ob(&c, "INFO.CALCDEPENDENCY()"); let tem = |t: &str, o: &str, rt: &str, ro: &str| assert!(d.iter().any(|x| x["OBJECT_TYPE"] == t && x["OBJECT"] == o && x["REFERENCED_OBJECT_TYPE"] == rt && x["REFERENCED_OBJECT"] == ro), "{t} {o} -> {rt} {ro}");
    tem("MEASURE", "Total", "COLUMN", "Valor"); tem("MEASURE", "Média", "MEASURE", "Total"); tem("MEASURE", "Média", "TABLE", "Vendas"); tem("CALC_COLUMN", "Dobro", "FUNCTION", "F.Dobro"); tem("ROWS_ALLOWED", "SoA", "COLUMN", "Categoria"); tem("HIERARCHY", "H", "COLUMN", "Produto"); assert!(d.iter().any(|x| x["OBJECT_TYPE"] == "ACTIVE_RELATIONSHIP"));
    let d = ob(&c, "INFO.CALCDEPENDENCY(\"QUERY\", \"EVALUATE ROW(\"\"x\"\", [Média])\")"); let n: Vec<&str> = d.iter().map(|x| txt(x, "REFERENCED_OBJECT")).collect(); assert_eq!(n, ["Média", "Total", "Vendas", "Valor"]);
    // restrições em pares, e o erro de quem erra
    assert_eq!(ob(&c, "INFO.TABLES(\"Name\", \"Vendas\")").len(), 1); assert_eq!(ob(&c, "INFO.VIEW.COLUMNS(\"Table\", \"Vendas\", \"IsHidden\", TRUE())").len(), 1); assert!(q(&c, "INFO.TABLES(\"Name\")").unwrap_err().contains("pares")); assert!(q(&c, "INFO.TABLES(\"Nada\", 1)").unwrap_err().contains("Nada")); assert!(q(&c, "INFO.NADA()").unwrap_err().contains("INFO.NADA"));
    // vira tabela calculada, que documenta o modelo e acompanha as mudanças
    tabela_salvar(&c, &r(json!({"nome": "Doc", "formula": "SELECTCOLUMNS(INFO.VIEW.MEASURES(), \"Medida\", [Name], \"Fórmula\", [Expression])"}))).unwrap(); let n = |x: &str| q(&c, x).unwrap()[0][0].clone(); assert_eq!(n("{ COUNTROWS(Doc) }"), 3); medida_salvar(&c, &r(json!({"tabela": "Vendas", "nome": "Nova", "formula": "1"}))).unwrap(); assert_eq!(n("{ COUNTROWS(Doc) }"), 4);
    // papel novo aparece sem reabrir
    objetos::papel_salvar(&c, &r(json!({"nome": "Outro", "tabelas": {}}))).unwrap(); assert_eq!(ob(&c, "INFO.ROLES()").len(), 2); objetos::parametro_criar(&c, &r(json!({"nome": "Campo", "tipo": "campos", "campos": [{"tabela": "Produtos", "coluna": "Produto"}, {"tabela": "Produtos", "coluna": "Categoria"}]}))).unwrap(); assert_eq!(ob(&c, "INFO.GROUPBYCOLUMNS()").len(), 1); assert!(txt(&ob(&c, "INFO.EXTENDEDPROPERTIES()")[0], "Value").contains("\"kind\":2"));
}
