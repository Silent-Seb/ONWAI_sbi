//! One tiny OpenAPI document per mapping rule (see `docs/mapping-rules.md`).

use std::collections::BTreeMap;

use sbi_codegen::emit::{self, EmitCtx};
use sbi_codegen::generate::{Built, build};
use sbi_codegen::ir::{Kind, Prim, Ty};
use sbi_codegen::loader::Corpus;
use sbi_codegen::partition::{Config, plan};

const FIXTURE: &str = r##"
openapi: 3.0.0
info: {title: Fixture API, version: 1.2.3}
paths: {}
components:
  schemas:
    NullValue: {enum: [null], description: JSON null}
    Color:
      type: string
      enum: [RED, DARK_GREEN, 3D]
    Flag:
      description: unquoted TRUE/FALSE are YAML booleans but string members here
      type: string
      enum:
        - TRUE
        - FALSE
    ColorExt:
      anyOf:
        - $ref: '#/components/schemas/Color'
        - type: string
    InlineExt:
      anyOf:
        - type: string
          enum: [ON, OFF]
        - type: string
    DnnRm: {type: string, nullable: true}
    ClashBase:
      type: object
      required: [id, items]
      properties:
        id: {type: string}
        items: {type: array, items: {type: object}}
    Narrowed:
      allOf:
        - $ref: '#/components/schemas/ClashBase'
        - type: object
          required: [items]
          properties:
            items: {type: array, items: {type: integer}}
            extra: {type: string}
    Extended:
      allOf:
        - $ref: '#/components/schemas/ClashBase'
        - type: object
          properties:
            more: {type: string}
    CondA:
      type: object
      required: [kind]
      properties: {kind: {type: string}}
    CondB:
      type: object
      required: [kind, group]
      properties: {kind: {type: string}, group: {type: string}}
    CondC:
      type: object
      required: [other]
      properties: {other: {type: string}}
    Cond:
      oneOf:
        - $ref: '#/components/schemas/CondA'
        - $ref: '#/components/schemas/CondC'
        - $ref: '#/components/schemas/CondB'
    CondOk:
      oneOf:
        - $ref: '#/components/schemas/CondB'
        - $ref: '#/components/schemas/CondC'
    Annotated:
      allOf:
        - $ref: '#/components/schemas/Color'
        - readOnly: true
          description: a described reference
    AnnotatedObject:
      type: object
      properties:
        id:
          allOf:
            - $ref: '#/components/schemas/Color'
            - readOnly: true
    Octets: {type: string, format: binary}
    AllDropped:
      allOf:
        - type: array
          items: {type: string}
        - oneOf:
            - type: array
              items: {type: integer}
            - type: object
              properties: {a: {type: string}}
    Small32: {type: integer, format: int32, minimum: 0, maximum: 100}
    Wide32: {type: integer, format: int32, minimum: 0, maximum: 4294967295}
    Big64: {type: integer, minimum: 0, maximum: 18446744073709551615}
    Signed64: {type: integer, format: int64}
    ColorRm:
      anyOf:
        - $ref: '#/components/schemas/Color'
        - $ref: '#/components/schemas/NullValue'
    Point:
      type: object
      required: [x, kind2]
      properties:
        x: {type: integer, format: int32}
        y: {type: number}
        type: {type: string}
        self: {type: string}
        kind: {$ref: '#/components/schemas/ColorRm'}
        kind2: {$ref: '#/components/schemas/Color'}
        maybe: {type: string, nullable: true}
        tags: {type: array, items: {type: string}}
        mode: {type: string, enum: [A, B]}
        5gGuti: {type: string}
        weird-name: {type: string}
        weird_name: {type: string}
    Base:
      type: object
      properties:
        id: {type: string}
    Derived:
      allOf:
        - $ref: '#/components/schemas/Base'
        - type: object
          required: [n]
          properties:
            n: {type: integer}
    Shape:
      oneOf:
        - $ref: '#/components/schemas/Point'
        - $ref: '#/components/schemas/Base'
        - type: array
          items: {type: string}
    Tree:
      type: object
      properties:
        children: {type: array, items: {$ref: '#/components/schemas/Tree'}}
        parent: {$ref: '#/components/schemas/Tree'}
    Bag: {type: object, additionalProperties: {type: integer}}
    Open:
      type: object
      properties: {a: {type: string}}
      additionalProperties: true
    Anything: {description: no type at all}
    Wrapped:
      allOf:
        - $ref: '#/components/schemas/Base'
      description: single-member allOf is just the member
    5GThing-Single: {type: object, properties: {a: {type: string}}}
    Option: {type: object, properties: {a: {type: string}}}
"##;

fn built() -> Built {
    let corpus = Corpus::from_strs(&[("TS99999_Fixture.yaml", FIXTURE)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    assert!(p.problems.is_empty(), "{:?}", p.problems);
    build(&corpus, &p)
}

fn kind<'a>(b: &'a Built, name: &str) -> &'a Kind {
    &b.modules[0]
        .items
        .iter()
        .find(|i| i.name == name)
        .unwrap_or_else(|| panic!("no item {name}"))
        .kind
}

fn fields<'a>(b: &'a Built, name: &str) -> &'a [sbi_codegen::ir::Field] {
    match kind(b, name) {
        Kind::Struct(f) => f,
        k => panic!("{name} is not a struct: {k:?}"),
    }
}

fn field<'a>(b: &'a Built, s: &str, json: &str) -> &'a sbi_codegen::ir::Field {
    fields(b, s)
        .iter()
        .find(|f| f.json == json)
        .unwrap_or_else(|| panic!("no field {json}"))
}

#[test]
fn module_identity() {
    let b = built();
    assert_eq!(b.modules[0].ident, "fixture");
    assert_eq!(b.modules[0].title.as_deref(), Some("Fixture API"));
}

#[test]
fn string_enums_and_variant_names() {
    let b = built();
    let Kind::StringEnum(vs) = kind(&b, "Color") else {
        panic!()
    };
    let got: Vec<(&str, &str)> = vs
        .iter()
        .map(|v| (v.ident.as_str(), v.json.as_str()))
        .collect();
    assert_eq!(
        got,
        [("Red", "RED"), ("DarkGreen", "DARK_GREEN"), ("_3D", "3D")]
    );
}

#[test]
fn unquoted_true_false_in_a_string_enum_are_the_uppercase_strings() {
    let b = built();
    let Kind::StringEnum(vs) = kind(&b, "Flag") else {
        panic!()
    };
    let got: Vec<(&str, &str)> = vs
        .iter()
        .map(|v| (v.ident.as_str(), v.json.as_str()))
        .collect();
    assert_eq!(got, [("True", "TRUE"), ("False", "FALSE")]);
}

#[test]
fn extensible_enums_and_removable_aliases() {
    let b = built();
    assert!(
        matches!(kind(&b, "ColorExt"), Kind::Alias(Ty::Ext(inner)) if matches!(**inner, Ty::Named(_)))
    );
    // inline enum member becomes its own `…Known` enum
    assert!(matches!(kind(&b, "InlineExt"), Kind::Alias(Ty::Ext(_))));
    assert!(matches!(kind(&b, "InlineExtKnown"), Kind::StringEnum(_)));
    // both Rm spellings give Nullable
    assert!(matches!(kind(&b, "ColorRm"), Kind::Alias(Ty::Nullable(_))));
    assert!(
        matches!(kind(&b, "DnnRm"), Kind::Alias(Ty::Nullable(inner)) if **inner == Ty::Prim(Prim::String))
    );
    assert!(matches!(
        kind(&b, "NullValue"),
        Kind::Alias(Ty::Prim(Prim::Unit))
    ));
}

#[test]
fn struct_fields_names_and_optionality() {
    let b = built();
    let f = |j: &str| field(&b, "Point", j);
    assert_eq!(f("x").ty, Ty::Prim(Prim::I32));
    assert!(f("x").required);
    assert_eq!(f("y").ty, Ty::Prim(Prim::F64));
    assert!(!f("y").required);
    assert_eq!(f("type").ident, "type_");
    assert_eq!(f("self").ident, "self_");
    assert_eq!(f("5gGuti").ident, "_5g_guti");
    assert_eq!(f("weird-name").ident, "weird_name");
    assert_eq!(
        f("weird_name").ident,
        "weird_name2",
        "colliding idents are numbered"
    );
    assert!(f("maybe").nullable);
    assert!(matches!(f("tags").ty, Ty::Vec(_)));
    // anonymous inline enum became a synthesised, named type
    assert!(matches!(&f("mode").ty, Ty::Named(id) if id.name == "PointMode"));
    assert!(matches!(kind(&b, "PointMode"), Kind::StringEnum(_)));
}

#[test]
fn composition_and_unions() {
    let b = built();
    let d = fields(&b, "Derived");
    assert!(d[0].flatten && matches!(&d[0].ty, Ty::Named(id) if id.name == "Base"));
    assert!(d.iter().any(|f| f.json == "n" && f.required));

    let Kind::Union(vs) = kind(&b, "Shape") else {
        panic!()
    };
    let names: Vec<&str> = vs.iter().map(|v| v.ident.as_str()).collect();
    // the array first: serde would read it into a struct member (see `union_members_are_ordered_…`)
    assert_eq!(names, ["StringList", "Point", "Base"]);

    assert!(matches!(kind(&b, "Wrapped"), Kind::Alias(Ty::Named(id)) if id.name == "Base"));
}

#[test]
fn maps_free_form_and_names() {
    let b = built();
    assert!(matches!(kind(&b, "Bag"), Kind::Alias(Ty::Map(v)) if **v == Ty::Prim(Prim::I64)));
    assert!(matches!(
        kind(&b, "Anything"),
        Kind::Alias(Ty::Prim(Prim::Json))
    ));
    let open = fields(&b, "Open");
    assert!(
        open.iter()
            .any(|f| f.flatten && f.ident == "additional_properties")
    );
    assert!(
        b.modules[0]
            .items
            .iter()
            .any(|i| i.name == "_5GThingSingle")
    );
}

#[test]
fn recursion_is_boxed_only_where_infinite() {
    let b = built();
    assert!(
        matches!(field(&b, "Tree", "children").ty, Ty::Vec(ref inner) if matches!(**inner, Ty::Named(_))),
        "Vec needs no box"
    );
    assert!(
        matches!(field(&b, "Tree", "parent").ty, Ty::Boxed(_)),
        "by-value self reference is boxed"
    );
    assert_eq!(b.boxed_edges, 1);
}

#[test]
fn emitted_source_parses_and_uses_qualified_paths() {
    let b = built();
    let ctx = EmitCtx {
        names: &b.names,
        aliases: &b.aliases,
        crate_name: "k",
    };
    let src = emit::types_rs(&b.modules[0], &ctx, "deadbeef").unwrap();
    // a schema called `Option` must not break the std paths used around it
    assert!(src.contains("pub struct Option"));
    assert!(src.contains("::std::option::Option<"));
    assert!(src.contains("pub type ColorRm = ::sbi_core::Nullable<"));
    assert!(src.contains("pub type ColorExt = ::sbi_core::ExtEnum<"));
    assert!(src.contains("#[serde(untagged)]"));
    assert!(src.contains("#[serde(flatten)]"));
    assert!(src.contains("::std::boxed::Box<"));
    assert!(src.contains("with = \"::sbi_core::nullable::field\""));
    assert!(src.contains("rename = \"type\""));
    assert!(src.contains("@generated by sbi-codegen from `TS99999_Fixture.yaml`"));
}

#[test]
fn integer_width_follows_the_declared_range() {
    let b = built();
    let prim = |n| match kind(&b, n) {
        Kind::Alias(Ty::Prim(p)) => *p,
        k => panic!("{n}: {k:?}"),
    };
    assert_eq!(prim("Small32"), Prim::I32);
    // `format: int32` next to a maximum of 2^32-1 (Uint32Rm in TS 29.571): the range wins
    assert_eq!(prim("Wide32"), Prim::I64);
    // 2^64-1 (Uint64): i64 would reject values above i64::MAX
    assert_eq!(prim("Big64"), Prim::U64);
    assert_eq!(prim("Signed64"), Prim::I64);
}

#[test]
fn allof_members_with_clashing_properties_are_merged_not_flattened() {
    let b = built();
    // `Narrowed` redeclares `items`: flatten would make serde route the key to one side only
    let f = fields(&b, "Narrowed");
    assert!(f.iter().all(|x| !x.flatten), "{f:?}");
    let names: Vec<&str> = f.iter().map(|x| x.json.as_str()).collect();
    assert_eq!(names, ["id", "items", "extra"]);
    let items = f.iter().find(|x| x.json == "items").unwrap();
    assert_eq!(
        items.ty,
        Ty::Vec(Box::new(Ty::Prim(Prim::I64))),
        "later member wins"
    );
    assert!(items.required && f[0].required, "required lists are merged");
    // without a clash the base stays a flattened field
    let g = fields(&b, "Extended");
    assert!(
        g[0].flatten && g.iter().filter(|x| x.flatten).count() == 1,
        "{g:?}"
    );
}

#[test]
fn union_members_that_another_member_shadows_are_tried_after_it() {
    let b = built();
    let order = |n: &str| -> Vec<String> {
        match kind(&b, n) {
            Kind::Union(vs) => vs
                .iter()
                .map(|v| match v.ty.as_ref().unwrap() {
                    Ty::Named(id) => id.name.clone(),
                    t => panic!("{t:?}"),
                })
                .collect(),
            k => panic!("{n}: {k:?}"),
        }
    };
    // CondA {kind} would swallow CondB {kind, group}: CondB first, the rest keeps the spec order
    assert_eq!(order("Cond"), ["CondB", "CondA", "CondC"]);
    // nothing is shadowed: spec order
    assert_eq!(order("CondOk"), ["CondB", "CondC"]);
}

#[test]
fn allof_annotation_wrappers_binary_and_dropped_members() {
    let b = built();
    // `allOf: [{$ref: Color}, {readOnly, description}]` is Color, not an empty struct
    assert!(matches!(kind(&b, "Annotated"), Kind::Alias(Ty::Named(id)) if id.name == "Color"));
    let id = &fields(&b, "AnnotatedObject")[0];
    assert!(
        matches!(&id.ty, Ty::Named(n) if n.name == "Color"),
        "{:?}",
        id.ty
    );
    // `format: binary` in a JSON schema is text on the wire
    assert!(matches!(
        kind(&b, "Octets"),
        Kind::Alias(Ty::Prim(Prim::Binary))
    ));
    let ctx = EmitCtx {
        names: &b.names,
        aliases: &b.aliases,
        crate_name: "k",
    };
    let src = emit::types_rs(&b.modules[0], &ctx, "deadbeef").unwrap();
    assert!(
        src.contains("pub type Octets = ::std::string::String;"),
        "{src}"
    );
    // every member dropped: keep the JSON instead of an empty struct that accepts only `{}`
    assert!(matches!(
        kind(&b, "AllDropped"),
        Kind::Alias(Ty::Prim(Prim::Json))
    ));
}

const AGGREGATOR: &str = r##"
openapi: 3.0.0
info: {title: Aggregator, version: 1.0.0}
servers: [{url: '{apiRoot}/nx-agg/v2'}]
paths:
  /things:
    $ref: 'TS99991_Part.yaml#/paths/~1things'
"##;

const PART: &str = r##"
openapi: 3.0.0
info: {title: Part, version: '-'}
paths:
  /things:
    get:
      operationId: ListThings
      responses: {'204': {description: ok}}
"##;

#[test]
fn a_file_without_servers_takes_the_base_path_of_the_file_that_lists_its_paths() {
    // TS 29.504 `Nudr_DR` points at the paths of TS 29.505 / 29.519, which carry no `servers` themselves
    let corpus = Corpus::from_strs(&[
        ("TS99990_Aggregator.yaml", AGGREGATOR),
        ("TS99991_Part.yaml", PART),
    ])
    .unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    assert!(p.problems.is_empty(), "{:?}", p.problems);
    let b = build(&corpus, &p);
    let base = |file: &str| {
        b.modules
            .iter()
            .find(|m| m.file == file)
            .unwrap()
            .service
            .base_path
            .clone()
    };
    assert_eq!(base("TS99991_Part.yaml"), "/nx-agg/v2");
    assert_eq!(base("TS99990_Aggregator.yaml"), "/nx-agg/v2");
}

#[test]
fn callbacks_with_a_fixed_path_are_mounted_there_and_routes_never_repeat() {
    use sbi_codegen::emit_server::callback_routes;
    use sbi_codegen::ir::{CallbackOp, Operation};

    let cb = |name: &str, expression: &str, method: &str| CallbackOp {
        name: name.into(),
        expression: expression.into(),
        op: Operation {
            name: name.into(),
            method: method.into(),
            ..Operation::default()
        },
    };
    let plain = cb("on_event", "{$request.body#/notifUri}", "POST");
    let update = cb("update", "{$request.body#/notificationUri}/update", "POST");
    let again = cb("update_ismf", "{$request.body#/ismfUri}/update", "POST");
    // the plain callback is named like another callback's fixed path
    let clash = cb("update", "{$request.body#/other}", "POST");
    assert_eq!(plain.path_suffix(), None);
    assert_eq!(update.path_suffix(), Some("/update"));
    assert_eq!(
        cb("x", "{$request.body#/u}/{id}", "POST").path_suffix(),
        None
    );
    assert_eq!(cb("x", "{$request.body#/u", "POST").path_suffix(), None);

    let routes = callback_routes(&[plain, update, again, clash]);
    assert_eq!(routes[0], "/on_event");
    assert_eq!(
        routes[1], "/update",
        "the first callback with that path gets it"
    );
    assert_eq!(
        routes[2], "/update_ismf",
        "a second one with the same path falls back"
    );
    assert_eq!(
        routes[3], "/update_",
        "a name that is taken gets a distinct route"
    );
    let mut unique = routes.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), routes.len());
}

const MISNAMED: &str = r##"
openapi: 3.0.0
info: {title: Misnamed, version: 1.0.0}
servers: [{url: '{apiRoot}/nx-mis/v1'}]
paths:
  /groups/{ueGroupId}/subs/{subsId}:
    get:
      operationId: GetNamedWrongly
      parameters:
        - {name: externalGroupId, in: path, required: true, schema: {type: string}}
        - {name: subsId, in: path, required: true, schema: {type: string}}
      responses: {'204': {description: ok}}
  /items/{itemId}:
    delete:
      operationId: DeleteUndeclared
      responses: {'204': {description: ok}}
  /plain/{a}:
    get:
      operationId: GetPlain
      parameters:
        - {name: a, in: path, required: true, schema: {type: string}}
        - {name: stray, in: path, required: true, schema: {type: string}}
      responses: {'204': {description: ok}}
"##;

#[test]
fn every_placeholder_of_a_path_gets_a_parameter_the_url_can_be_built_from() {
    let corpus = Corpus::from_strs(&[("TS99992_Misnamed.yaml", MISNAMED)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    let b = build(&corpus, &p);
    let m = &b.modules[0];
    let path_names = |op: &str| -> Vec<String> {
        m.ops
            .iter()
            .find(|o| o.name == op)
            .unwrap_or_else(|| panic!("no op {op}"))
            .params
            .iter()
            .filter(|p| p.location == sbi_codegen::ir::ParamIn::Path)
            .map(|p| p.name.clone())
            .collect()
    };
    // `{ueGroupId}` is the one declared as `externalGroupId`
    assert_eq!(path_names("get_named_wrongly"), ["ueGroupId", "subsId"]);
    // `{itemId}` is not declared at all: it is a string parameter
    assert_eq!(path_names("delete_undeclared"), ["itemId"]);
    // a declared path parameter without a placeholder cannot be sent and is dropped
    assert_eq!(path_names("get_plain"), ["a"]);
    assert!(
        b.warnings.iter().any(|w| w.contains("`itemId`")),
        "{:?}",
        b.warnings
    );
}

const UNIONS: &str = r##"
openapi: 3.0.0
info: {title: Unions, version: 1.0.0}
paths: {}
components:
  schemas:
    Item:
      type: object
      properties: {consumerNfType: {type: string}}
    Group:
      type: object
      properties: {and: {type: array, items: {type: string}}}
    Mixed:
      oneOf:
        - {$ref: '#/components/schemas/Item'}
        - {type: number}
        - {type: array, items: {type: string}}
        - {type: integer}
    Conditions:
      oneOf:
        - {$ref: '#/components/schemas/Item'}
        - {$ref: '#/components/schemas/Group'}
    Distinct:
      oneOf:
        - type: object
          required: [a]
          properties: {a: {type: string}}
        - type: object
          required: [b]
          properties: {b: {type: string}}
"##;

#[test]
fn union_members_are_ordered_array_integer_other_number_and_tied_ones_are_ranked_by_keys() {
    use sbi_codegen::ir::Kind;
    let corpus = Corpus::from_strs(&[("TS99993_Unions.yaml", UNIONS)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    let b = build(&corpus, &p);
    let union = |name: &str| match &b.modules[0]
        .items
        .iter()
        .find(|i| i.name == name)
        .unwrap()
        .kind
    {
        Kind::Union(vs) => vs.clone(),
        other => panic!("{other:?}"),
    };
    // serde reads an array into a struct and an integer into a float: array, integer, the rest, number
    let kinds: Vec<String> = union("Mixed")
        .iter()
        .map(|v| format!("{:?}", v.ty.as_ref().unwrap()))
        .collect();
    assert!(kinds[0].starts_with("Vec"), "{kinds:?}");
    assert!(
        kinds[1].contains("I64") || kinds[1].contains("I32"),
        "{kinds:?}"
    );
    assert!(kinds[2].starts_with("Named"), "{kinds:?}");
    assert!(kinds[3].contains("F64"), "{kinds:?}");
    // two all-optional objects cannot be told apart by their required properties: ranked by keys
    assert!(union("Conditions").iter().all(|v| v.props.is_some()));
    assert_eq!(
        union("Conditions")[1].props.as_deref(),
        Some(&["and".to_string()][..])
    );
    // members told apart by what they require keep the plain untagged order
    assert!(union("Distinct").iter().all(|v| v.props.is_none()));
}

const REMOVABLE_ENUM: &str = r##"
openapi: 3.0.0
info: {title: RemovableEnum, version: 1.0.0}
paths: {}
components:
  schemas:
    NullValue:
      type: string
      enum: [null]
      nullable: true
    Protocol:
      anyOf:
        - {type: string, enum: [NO_INFORMATION, SIP]}
        - {$ref: '#/components/schemas/NullValue'}
        - {type: string}
    Rule:
      type: object
      properties:
        protocol: {$ref: '#/components/schemas/Protocol'}
"##;

#[test]
fn an_extensible_enum_that_allows_null_is_a_removable_extensible_enum() {
    use sbi_codegen::ir::Kind;
    let corpus = Corpus::from_strs(&[("TS99994_Removable.yaml", REMOVABLE_ENUM)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    let b = build(&corpus, &p);
    let item = b.modules[0]
        .items
        .iter()
        .find(|i| i.name == "Protocol")
        .unwrap();
    // `Nullable<ExtEnum<ProtocolKnown>>`: absent, `null` (remove) and a value, known or not, stay apart
    match &item.kind {
        Kind::Alias(Ty::Nullable(inner)) => assert!(matches!(**inner, Ty::Ext(_)), "{inner:?}"),
        other => panic!("{other:?}"),
    }
}

const NULLABLE_PROPERTIES: &str = r##"
openapi: 3.0.0
info: {title: NullableProperties, version: 1.0.0}
paths: {}
components:
  schemas:
    Info:
      type: object
      properties: {a: {type: string}}
    Patch:
      type: object
      required: [must]
      properties:
        must: {type: string, nullable: true}
        flag: {type: boolean, nullable: true}
        list: {type: array, items: {type: string}, nullable: true}
        info: {$ref: '#/components/schemas/Info', nullable: true}
        plain: {type: string}
"##;

#[test]
fn an_optional_property_that_may_be_null_keeps_absent_null_and_value_apart() {
    let corpus = Corpus::from_strs(&[("TS99995_Nullable.yaml", NULLABLE_PROPERTIES)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    let b = build(&corpus, &p);
    let b0 = &b;
    let f = |name: &str| fields(b0, "Patch").iter().find(|f| f.json == name).unwrap();
    for optional_nullable in ["flag", "list", "info"] {
        assert!(
            matches!(f(optional_nullable).ty, Ty::Nullable(_)),
            "{optional_nullable}: {:?}",
            f(optional_nullable).ty
        );
    }
    // required ones are `Option<T>` without skipping, and an unflagged property is plain
    assert!(!matches!(f("must").ty, Ty::Nullable(_)));
    assert!(!matches!(f("plain").ty, Ty::Nullable(_)));
}

const FORM: &str = r##"
openapi: 3.0.0
info: {title: Form, version: 1.0.0}
servers: [{url: '{apiRoot}/nx-form/v1'}]
paths:
  /token:
    post:
      operationId: Token
      requestBody:
        required: true
        content:
          application/x-www-form-urlencoded:
            schema: {$ref: '#/components/schemas/TokenReq'}
            encoding:
              plmn: {contentType: application/json}
      responses: {'204': {description: ok}}
  /raw:
    post:
      operationId: Raw
      requestBody:
        content:
          application/x-www-form-urlencoded: {}
      responses: {'204': {description: ok}}
components:
  schemas:
    Plmn:
      type: object
      properties: {mcc: {type: string}}
    Nf:
      anyOf:
        - {type: string, enum: [AMF, SMF]}
        - {type: string}
    Count: {type: integer}
    TokenReq:
      type: object
      required: [grant_type]
      properties:
        grant_type: {type: string}
        nf: {$ref: '#/components/schemas/Nf'}
        count: {$ref: '#/components/schemas/Count'}
        on: {type: boolean}
        plmn: {$ref: '#/components/schemas/Plmn'}
        ids: {type: array, items: {type: integer}}
        names: {type: array, items: {$ref: '#/components/schemas/Nf'}}
        any: {$ref: '#/components/schemas/Plmn'}
"##;

#[test]
fn a_form_body_is_typed_and_each_property_says_how_it_is_written() {
    use sbi_codegen::ir::MediaClass;
    let corpus = Corpus::from_strs(&[("TS99996_Form.yaml", FORM)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    let b = build(&corpus, &p);
    let op = |n: &str| b.modules[0].ops.iter().find(|o| o.name == n).unwrap();
    let body = &op("token").request.as_ref().unwrap().bodies[0];
    assert_eq!(body.class, MediaClass::Form);
    assert!(body.ty.is_some());
    let kinds: BTreeMap<&str, &str> = body.form.iter().map(|(n, k)| (n.as_str(), *k)).collect();
    assert_eq!(kinds["grant_type"], "Text");
    assert_eq!(kinds["nf"], "Text"); // an extensible enum is text
    assert_eq!(kinds["count"], "Int"); // through a `$ref`
    assert_eq!(kinds["on"], "Bool");
    assert_eq!(kinds["plmn"], "Json"); // `encoding` says JSON
    assert_eq!(kinds["any"], "Json"); // an object has no other rule
    assert_eq!(kinds["ids"], "IntList");
    assert_eq!(kinds["names"], "TextList");
    // a form without a schema has nothing to map the pairs to: raw bytes
    let raw = &op("raw").request.as_ref().unwrap().bodies[0];
    assert_eq!(raw.class, MediaClass::Binary);
}

const ARRAYS: &str = r##"
openapi: 3.0.0
info: {title: Arrays, version: 1.0.0}
servers: [{url: '{apiRoot}/nx-arr/v1'}]
paths:
  /sets/{ids}:
    get:
      operationId: GetSets
      parameters:
        - {name: ids, in: path, required: true, schema: {$ref: '#/components/schemas/Ids'}}
        - name: names
          in: query
          required: true
          style: form
          explode: false
          schema: {$ref: '#/components/schemas/Names'}
        - name: opt
          in: query
          schema: {$ref: '#/components/schemas/Names'}
        - name: one
          in: query
          schema: {$ref: '#/components/schemas/Name'}
      responses: {'204': {description: ok}}
components:
  schemas:
    Name: {type: string}
    Names: {type: array, items: {$ref: '#/components/schemas/Name'}, minItems: 1}
    Ids: {$ref: '#/components/schemas/Names'}
"##;

#[test]
fn a_parameter_whose_schema_refers_to_an_array_is_a_list_not_json_text() {
    let corpus = Corpus::from_strs(&[("TS99995_Arrays.yaml", ARRAYS)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    let b = build(&corpus, &p);
    let ctx = EmitCtx {
        names: &b.names,
        aliases: &b.aliases,
        crate_name: "k",
    };
    let client = sbi_codegen::emit_client::client_rs(&b.modules[0], &ctx, "deadbeef").unwrap();
    let server = sbi_codegen::emit_server::server_rs(&b.modules[0], &ctx, "deadbeef").unwrap();
    // an alias of an alias of an array is still an array
    assert!(client.contains("uri::list_to_string(ids)"), "{client}");
    assert!(server.contains("req.path_csv(\"ids\")"), "{server}");
    assert!(client.contains("query.push_values_csv(\"names\", names)"));
    assert!(server.contains("query.require_csv(\"names\")"));
    // no style: `form` + `explode: true`, repeated pairs
    assert!(client.contains("push_values_exploded(\"opt\", v)"));
    assert!(server.contains("query.get_exploded(\"opt\")"));
    // a parameter of a non-array alias is unchanged
    assert!(client.contains("query.push_value(\"one\", v)"));
    assert!(server.contains("query.get(\"one\")"));
}

const WILDCARD: &str = r##"
openapi: 3.0.0
info: {title: Wild, version: 1.0.0}
servers: [{url: '{apiRoot}/nx-wild/v1'}]
paths:
  /blocks:
    put:
      operationId: PutBlock
      requestBody:
        required: true
        content:
          '*/*': {schema: {type: string, format: binary}}
      responses:
        '200':
          description: ok
          content:
            '*/*': {schema: {type: string, format: binary}}
  /records:
    put:
      operationId: PutRecord
      requestBody:
        required: true
        content:
          multipart/mixed: {schema: {type: object}}
      responses:
        '200':
          description: ok
          content:
            multipart/parallel: {schema: {type: object}}
"##;

#[test]
fn a_media_range_is_not_written_as_a_content_type_and_multipart_subtypes_are_kept() {
    use sbi_codegen::ir::MediaClass;
    let corpus = Corpus::from_strs(&[("TS99994_Wild.yaml", WILDCARD)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    let b = build(&corpus, &p);
    let op = |n: &str| b.modules[0].ops.iter().find(|o| o.name == n).unwrap();
    let block = &op("put_block").request.as_ref().unwrap().bodies[0];
    assert_eq!(block.class, MediaClass::Binary);
    assert_eq!(block.content_type, "application/octet-stream");
    let rec = &op("put_record").request.as_ref().unwrap().bodies[0];
    assert_eq!(rec.class, MediaClass::Multipart);
    let ctx = EmitCtx {
        names: &b.names,
        aliases: &b.aliases,
        crate_name: "k",
    };
    let client = sbi_codegen::emit_client::client_rs(&b.modules[0], &ctx, "deadbeef").unwrap();
    let ops = sbi_codegen::emit_client::ops_rs(&b.modules[0], &ctx, "deadbeef").unwrap();
    assert!(
        client.contains("req.multipart_as(\"mixed\", body)"),
        "{client}"
    );
    assert!(
        ops.contains("multipart_reply_as(\"parallel\", 200"),
        "{ops}"
    );
    assert!(!client.contains("\"*/*\"") && !ops.contains("\"*/*\""));
}

const QUOTED_ENUM: &str = r##"
openapi: 3.0.0
info: {title: Quote, version: 1.0.0}
servers: [{url: '{apiRoot}/nx-q/v1'}]
paths: {}
components:
  schemas:
    Reason:
      anyOf:
        - type: string
          enum:
            - AUTHENTICATION_FAILURE
            - SECURITY_MODE_REJECT"
            - UNSPECIFIED
        - type: string
"##;

#[test]
fn a_stray_quote_in_an_enum_member_is_a_typo_and_is_dropped() {
    let corpus = Corpus::from_strs(&[("TS99993_Quote.yaml", QUOTED_ENUM)]).unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let p = plan(&names, &BTreeMap::new(), &cfg);
    let b = build(&corpus, &p);
    let ctx = EmitCtx {
        names: &b.names,
        aliases: &b.aliases,
        crate_name: "k",
    };
    let src = emit::types_rs(&b.modules[0], &ctx, "deadbeef").unwrap();
    assert!(src.contains("rename = \"SECURITY_MODE_REJECT\""), "{src}");
    assert!(!src.contains("SECURITY_MODE_REJECT\\\""), "{src}");
}
