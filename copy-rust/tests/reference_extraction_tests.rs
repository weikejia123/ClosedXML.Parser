use closedxml_parser::parser::{parse_a1_default, parse_r1c1_default};
use closedxml_parser::references::{extract_references, ReferenceKind, ReferenceRole};

fn kinds(formula: &str) -> Vec<(&'static str, &'static str)> {
    extract_references(&parse_a1_default(formula).unwrap())
        .iter()
        .map(|item| (item.kind.as_str(), item.node_type))
        .collect()
}

#[test]
fn direct_a1_references_are_static() {
    let refs = extract_references(&parse_a1_default("Sheet1!A1 + B2").unwrap());
    assert_eq!(refs.len(), 2);
    assert!(refs.iter().all(|r| r.kind == ReferenceKind::Static));
    assert_eq!(refs[0].sheet.as_deref(), Some("Sheet1"));
    assert_eq!(refs[0].area.unwrap().display_a1(), "A1");
    assert_eq!(refs[1].area.unwrap().display_a1(), "B2");
}

#[test]
fn r1c1_relative_references_are_contextual() {
    let node = parse_r1c1_default("R[-1]C[2]").unwrap();
    let refs = extract_references(&node);
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].kind, ReferenceKind::Contextual);

    let absolute = parse_r1c1_default("R1C1").unwrap();
    let refs = extract_references(&absolute);
    assert_eq!(refs[0].kind, ReferenceKind::Static);
}

#[test]
fn function_arguments_are_extracted() {
    let refs = extract_references(&parse_a1_default("SUM(A1:B2, C3)").unwrap());
    assert_eq!(refs.len(), 2);
    assert!(refs.iter().all(|r| r.kind == ReferenceKind::Static));
}

#[test]
fn indirect_and_offset_make_nested_references_dynamic() {
    let refs = extract_references(&parse_a1_default("INDIRECT(A1)").unwrap());
    assert_eq!(refs.len(), 2);
    assert_eq!(refs[0].kind, ReferenceKind::Dynamic);
    assert_eq!(refs[0].role, ReferenceRole::DynamicTarget);
    assert_eq!(refs[0].name.as_deref(), Some("INDIRECT"));
    assert_eq!(refs[1].kind, ReferenceKind::Dynamic);
    assert_eq!(refs[1].role, ReferenceRole::DynamicArgument);
    assert_eq!(refs[1].dynamic_parent.as_deref(), Some("INDIRECT"));

    let refs = extract_references(&parse_a1_default("OFFSET(A1, 1, 1)").unwrap());
    assert_eq!(refs.len(), 2);
    assert_eq!(refs[0].kind, ReferenceKind::Dynamic);
    assert_eq!(refs[0].role, ReferenceRole::DynamicTarget);
    assert_eq!(refs[1].role, ReferenceRole::DynamicArgument);
}

#[test]
fn defined_names_are_symbolic_and_dynamic() {
    let refs = extract_references(&parse_a1_default("MyName").unwrap());
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].kind, ReferenceKind::Dynamic);
    assert_eq!(refs[0].name.as_deref(), Some("MyName"));

    let refs = extract_references(&parse_a1_default("Sheet1!MyName").unwrap());
    assert_eq!(refs[0].kind, ReferenceKind::Dynamic);
    assert_eq!(refs[0].sheet.as_deref(), Some("Sheet1"));
}

#[test]
fn structured_references_are_contextual() {
    let refs = extract_references(&parse_a1_default("Table1[#Data]").unwrap());
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].kind, ReferenceKind::Contextual);
    assert_eq!(refs[0].table.as_deref(), Some("Table1"));
    assert!(refs[0]
        .structured_area
        .unwrap()
        .contains(closedxml_parser::reference::StructuredReferenceArea::DATA));
}

#[test]
fn external_and_3d_references_are_flagged() {
    let refs = extract_references(&parse_a1_default("[2]Sheet1!A1").unwrap());
    assert_eq!(refs.len(), 1);
    assert!(refs[0].is_external);
    assert_eq!(refs[0].workbook_index, Some(2));

    let refs = extract_references(&parse_a1_default("First:Last!A1").unwrap());
    assert_eq!(refs.len(), 1);
    assert!(refs[0].is_3d);
    assert_eq!(refs[0].sheet.as_deref(), Some("First:Last"));
    assert_eq!(refs[0].first_sheet.as_deref(), Some("First"));
    assert_eq!(refs[0].last_sheet.as_deref(), Some("Last"));
}

#[test]
fn cell_function_self_reference_is_extracted() {
    let refs = extract_references(&parse_a1_default("A1(TRUE)").unwrap());
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].node_type, "cellFunction");
    assert_eq!(refs[0].role, ReferenceRole::Direct);
    assert!(refs[0].cell.is_some());
    assert_eq!(refs[0].cell.unwrap().display_a1(), "A1");
}

#[test]
fn non_dynamic_function_arguments_remain_direct() {
    let refs = extract_references(&parse_a1_default("SUM(A1)").unwrap());
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].role, ReferenceRole::Direct);
    assert_eq!(refs[0].kind, ReferenceKind::Static);
}

#[test]
fn non_reference_nodes_produce_no_occurrences() {
    assert!(extract_references(&parse_a1_default("1+2*3").unwrap()).is_empty());
    assert!(extract_references(&parse_a1_default("\"A1\" & MyName").unwrap()).len() == 1);
    assert_eq!(kinds("TRUE"), Vec::<(&'static str, &'static str)>::new());
}
