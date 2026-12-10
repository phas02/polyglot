//! A call of a function by its qualified name (`schema.f(x)`, `catalog.schema.f(x)`) is a function call:
//! its arguments are read, and the rest of the select list keeps its lineage.

use polyglot_sql::{analyze_query, AnalyzeQueryOptions, DialectType, ValidationSchema};
use serde_json::{json, Value};

fn read(sql: &str) -> Value {
    let schema: ValidationSchema = serde_json::from_value(json!({"tables": [
        {"name": "t", "schema": "s", "columns": [
            {"name": "k", "type": "bigint"}, {"name": "v", "type": "double"}]}]}))
    .unwrap();
    let options = AnalyzeQueryOptions {
        complexity_guard: None,
        dialect: DialectType::DuckDB,
        schema: Some(schema),
    };
    serde_json::to_value(analyze_query(sql, options).unwrap()).unwrap()
}

/// Per output column the source columns its value comes from, as `column<source,source`.
fn sources(sql: &str) -> Vec<String> {
    let read = read(sql);
    let mut all: Vec<String> = read["projections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let mut from: Vec<&str> = p["upstream"]
                .as_array()
                .unwrap()
                .iter()
                .map(|u| u["column"].as_str().unwrap())
                .collect();
            from.sort_unstable();
            format!("{}<{}", p["name"].as_str().unwrap(), from.join(","))
        })
        .collect();
    all.sort();
    all
}

#[test]
fn a_function_called_with_a_schema_reads_its_arguments_and_names_no_column() {
    assert_eq!(
        sources("SELECT x.*, lib.f(x.v, 1) AS w FROM s.t AS x"),
        ["k<k", "v<v", "w<v"]
    );
}

#[test]
fn a_function_called_with_a_catalog_and_a_schema_leaves_the_star_expanded() {
    assert_eq!(
        sources("SELECT x.*, cat.lib.f(x.v, 1) AS w FROM s.t AS x"),
        ["k<k", "v<v", "w<v"]
    );
    assert_eq!(
        sources("SELECT x.*, [CASE WHEN cat.lib.f(x.v, 1, r := {'k': x.k}) THEN 'a' END] AS w FROM s.t AS x"),
        ["k<k", "v<v", "w<k,v"]
    );
}

#[test]
fn a_method_called_on_a_column_still_reads_the_column() {
    assert_eq!(sources("SELECT v.abs() AS w FROM s.t"), ["w<v"]);
    assert_eq!(sources("SELECT x.v.abs() AS w FROM s.t AS x"), ["w<v"]);
}
