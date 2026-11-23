//! Operation lowering (parameters, bodies, responses) on tiny fixtures.

use std::collections::BTreeMap;

use sbi_codegen::emit::EmitCtx;
use sbi_codegen::emit_client::client_rs;
use sbi_codegen::generate::{Built, build};
use sbi_codegen::ir::{MediaClass, Module, Operation, ParamIn, Ty};
use sbi_codegen::loader::Corpus;
use sbi_codegen::partition::{Config, plan};

const COMMON: &str = r##"
openapi: 3.0.0
info: {title: Common, version: 1.0.0}
paths: {}
components:
  schemas:
    ProblemDetails: {type: object, properties: {cause: {type: string}}}
    Redirect: {type: object, properties: {cause: {type: string}}}
  responses:
    '307':
      description: Temporary Redirect
      headers: {Location: {schema: {type: string}}}
      content:
        application/json: {schema: {$ref: '#/components/schemas/Redirect'}}
    '400':
      description: Bad request
      content:
        application/problem+json: {schema: {$ref: '#/components/schemas/ProblemDetails'}}
  parameters:
    pageSize: {name: page-size, in: query, schema: {type: integer, format: int32}}
"##;

const SVC: &str = r##"
openapi: 3.0.0
info: {title: Things, version: 2.0.0}
servers:
  - url: '{apiRoot}/nsvc/v1'
security:
  - {}
  - oAuth2ClientCredentials: [nsvc, nsvc:things]
paths:
  /things/{thingId}:
    parameters:
      - name: thingId
        in: path
        required: true
        schema: {type: string}
    get:
      operationId: GetThing
      summary: Read a thing
      parameters:
        - name: limit
          in: query
          schema: {type: integer}
        - name: tags
          in: query
          style: form
          explode: false
          schema: {type: array, items: {type: string}}
        - name: ids
          in: query
          schema: {type: array, items: {type: string}}
        - name: filter
          in: query
          content:
            application/json: {schema: {$ref: '#/components/schemas/Filter'}}
        - name: If-None-Match
          in: header
          schema: {type: string}
        - $ref: 'TS99999_Common.yaml#/components/parameters/pageSize'
      responses:
        '200':
          description: ok
          content:
            application/json: {schema: {$ref: '#/components/schemas/Thing'}}
        '307': {$ref: 'TS99999_Common.yaml#/components/responses/307'}
        '400': {$ref: 'TS99999_Common.yaml#/components/responses/400'}
        '404':
          description: custom error
          content:
            application/json: {schema: {$ref: '#/components/schemas/ThingError'}}
            application/problem+json: {schema: {$ref: 'TS99999_Common.yaml#/components/schemas/ProblemDetails'}}
        default: {description: anything else}
    put:
      operationId: UpdateThing
      requestBody:
        required: true
        content:
          application/json: {schema: {$ref: '#/components/schemas/Thing'}}
          application/merge-patch+json: {schema: {$ref: '#/components/schemas/Thing'}}
      responses:
        '204': {description: updated}
  /things:
    post:
      requestBody:
        content:
          multipart/related:
            schema:
              type: object
              properties:
                jsonData: {$ref: '#/components/schemas/Thing'}
                blob: {type: string, format: binary}
      responses:
        '201':
          description: created
          content:
            application/json: {schema: {$ref: '#/components/schemas/Thing'}}
            multipart/related: {schema: {type: object}}
      callbacks:
        onThingChange:
          '{$request.body#/notifyUri}':
            post:
              operationId: ThingChangeNotify
              requestBody:
                content:
                  application/json: {schema: {$ref: '#/components/schemas/Thing'}}
              responses:
                '204': {description: ok}
  /moved:
    $ref: 'Other.yaml#/paths/~1moved'
components:
  schemas:
    Thing: {type: object, properties: {id: {type: string}}}
    ThingError: {type: object, properties: {why: {type: string}}}
    Filter: {type: object, properties: {a: {type: string}}}
"##;

fn built() -> Built {
    let corpus = Corpus::from_strs(&[
        ("TS99999_Common.yaml", COMMON),
        ("TS99998_Things.yaml", SVC),
    ])
    .unwrap();
    let cfg =
        Config::parse("[[crate]]\nname='k'\nkernel=true\n[[crate]]\nname='d'\ndefault=true\n")
            .unwrap();
    let names: Vec<String> = corpus.files.keys().cloned().collect();
    let edges = sbi_codegen::graph::file_edges(&corpus);
    let p = plan(&names, &edges, &cfg);
    assert!(p.problems.is_empty(), "{:?}", p.problems);
    build(&corpus, &p)
}

fn things(b: &Built) -> &Module {
    b.modules
        .iter()
        .find(|m| m.file == "TS99998_Things.yaml")
        .unwrap()
}

fn op<'a>(b: &'a Built, name: &str) -> &'a Operation {
    things(b)
        .ops
        .iter()
        .find(|o| o.name == name)
        .unwrap_or_else(|| panic!("no op {name}"))
}

#[test]
fn service_facts() {
    let b = built();
    let m = things(&b);
    assert_eq!(m.service.base_path, "/nsvc/v1");
    assert_eq!(m.service.scope.as_deref(), Some("nsvc"));
    assert_eq!(m.service.client_ident, "ThingsClient");
    assert_eq!(m.ops.len(), 3, "the `$ref` path item is skipped");
    assert!(
        b.warnings
            .iter()
            .any(|w| w.contains("1 path item(s) are `$ref`s"))
    );
}

#[test]
fn parameters_are_ordered_and_classified() {
    let b = built();
    let get = op(&b, "get_thing");
    let got: Vec<(&str, ParamIn, bool)> = get
        .params
        .iter()
        .map(|p| (p.name.as_str(), p.location, p.required))
        .collect();
    assert_eq!(
        got,
        [
            ("thingId", ParamIn::Path, true), // inherited from the path item, listed first
            ("limit", ParamIn::Query, false),
            ("tags", ParamIn::Query, false),
            ("ids", ParamIn::Query, false),
            ("filter", ParamIn::Query, false),
            ("page-size", ParamIn::Query, false), // `$ref` to a parameter in another file
            ("If-None-Match", ParamIn::Header, false),
        ]
    );
    let p = |n: &str| get.params.iter().find(|p| p.name == n).unwrap();
    assert!(
        !p("tags").explode,
        "style form + explode false → comma separated"
    );
    assert!(p("ids").explode, "form defaults to explode");
    assert!(p("filter").as_json);
    assert_eq!(p("page-size").ident, "page_size");
}

#[test]
fn responses_collapse_standard_problems_and_keep_custom_ones() {
    let b = built();
    let get = op(&b, "get_thing");
    let idents: Vec<&str> = get.responses.iter().map(|r| r.ident.as_str()).collect();
    assert_eq!(
        idents,
        ["Ok200", "TemporaryRedirect307", "NotFound404"],
        "400 is collapsed, `default` ignored"
    );
    assert_eq!(get.responses[1].headers, ["Location"]);
    let nf = &get.responses[2];
    assert_eq!(
        nf.bodies.iter().map(|b| b.class).collect::<Vec<_>>(),
        [MediaClass::Json, MediaClass::Problem]
    );
    assert!(
        nf.enum_ident.is_some(),
        "several media types need a body enum"
    );
    assert!(
        matches!(&get.problem_ty, Some(Ty::Named(id)) if id.name == "ProblemDetails" && id.file == "TS99999_Common.yaml")
    );
}

#[test]
fn request_bodies() {
    let b = built();
    let put = op(&b, "update_thing");
    let rb = put.request.as_ref().unwrap();
    assert!(rb.required);
    assert_eq!(
        rb.bodies.iter().map(|b| b.class).collect::<Vec<_>>(),
        [MediaClass::Json, MediaClass::MergePatch]
    );
    assert_eq!(rb.enum_ident.as_deref(), Some("UpdateThingBody"));

    let post = things(&b).ops.iter().find(|o| o.method == "POST").unwrap();
    assert_eq!(
        post.name, "post_things",
        "no operationId: derived from method and path"
    );
    let rb = post.request.as_ref().unwrap();
    assert_eq!(rb.bodies.len(), 1);
    assert_eq!(rb.bodies[0].class, MediaClass::Multipart);
    assert!(rb.enum_ident.is_none());
}

#[test]
fn client_source_parses_and_has_the_expected_surface() {
    let b = built();
    let m = things(&b);
    let ctx = EmitCtx {
        names: &b.names,
        aliases: &b.aliases,
        crate_name: &m.crate_name,
    };
    let client = client_rs(m, &ctx, "deadbeef").unwrap();
    for needle in [
        "use super::ops::*;",
        "pub struct ThingsClient<T, A",
        "pub async fn get_thing(",
        "thing_id: &str",
        "options: &GetThingOptions",
        "query.push_values_csv(\"tags\"",
        "query.push_values_exploded(\"ids\"",
        "query.push_json(\"filter\"",
        "req.header_named(\"If-None-Match\"",
        "req.multipart_related(body)",
        "\"application/merge-patch+json\"",
    ] {
        assert!(
            client.contains(needle),
            "missing `{needle}` in generated client:\n{client}"
        );
    }
    // the types shared with the server live in ops.rs
    let ops = sbi_codegen::emit_client::ops_rs(m, &ctx, "deadbeef").unwrap();
    for needle in [
        "pub struct GetThingOptions",
        "pub enum GetThingResponse",
        "TemporaryRedirect307(",
        "Problem(::sbi_core::client::ProblemReply<",
        "Other(::sbi_core::client::Response)",
        "pub enum UpdateThingBody",
        "pub fn from_response",
        "pub fn into_outgoing",
    ] {
        assert!(
            ops.contains(needle),
            "missing `{needle}` in generated ops:\n{ops}"
        );
    }
    assert!(!client.contains("pub enum GetThingResponse"));
    let _ = BTreeMap::<u8, u8>::new();
}

#[test]
fn verification_slices_include_clients() {
    use sbi_codegen::generate::emit_slice;
    use sbi_codegen::slice::{client_node, closure, reference_graph};

    let b = built();
    let g = reference_graph(&b.modules);
    let node = client_node("TS99998_Things.yaml");
    assert!(
        g.contains_key(&node),
        "every module with operations has a client node"
    );
    assert!(
        !g.contains_key(&client_node("TS99999_Common.yaml")),
        "no operations, no client"
    );

    let keep = closure(&g, &node);
    // the client pulls in the schemas its operations use, including the other file's ProblemDetails
    assert!(keep.iter().any(|t| t.name == "Thing"));
    assert!(
        keep.iter()
            .any(|t| t.file == "TS99999_Common.yaml" && t.name == "ProblemDetails")
    );
    let files = emit_slice(&b, &keep, "deadbeef", "/nonexistent/sbi-core", "slice").unwrap();
    assert!(
        files.contains_key("src/things/client.rs"),
        "slice crate must contain the client: {:?}",
        files.keys()
    );
}

#[test]
fn callbacks_become_notifier_and_receiver_code() {
    let b = built();
    let m = things(&b);
    assert_eq!(m.callbacks.len(), 1);
    let cb = &m.callbacks[0];
    assert_eq!(cb.name, "onThingChange");
    assert_eq!(cb.expression, "{$request.body#/notifyUri}");
    assert_eq!(cb.op.name, "thing_change_notify");
    assert!(
        cb.op.params.is_empty(),
        "the runtime expression is not a path parameter: {:?}",
        cb.op.params
    );
    assert!(
        !b.warnings.iter().any(|w| w.contains("has no parameter")),
        "{:?}",
        b.warnings
    );

    let ctx = EmitCtx {
        names: &b.names,
        aliases: &b.aliases,
        crate_name: &m.crate_name,
    };
    let client = client_rs(m, &ctx, "deadbeef").unwrap();
    for needle in [
        "pub struct ThingsNotifier<T, A",
        "pub async fn thing_change_notify(&self, callback_uri: &str",
        "callback_uri.to_string()",
    ] {
        assert!(client.contains(needle), "missing `{needle}` in:\n{client}");
    }
    let server = sbi_codegen::emit_server::server_rs(m, &ctx, "deadbeef").unwrap();
    for needle in [
        "pub trait ThingsNotifications",
        "pub fn callback_router",
        "\"/thing_change_notify\"",
    ] {
        assert!(server.contains(needle), "missing `{needle}` in:\n{server}");
    }
    let ops = sbi_codegen::emit_client::ops_rs(m, &ctx, "deadbeef").unwrap();
    assert!(
        ops.contains("pub enum ThingChangeNotifyResponse"),
        "callback response types live in ops.rs"
    );
}

#[test]
fn oauth2_scope_sets_are_extracted_and_guard_the_router() {
    let b = built();
    // root `security: [{}, oAuth2ClientCredentials: [nsvc, nsvc:things]]`: the empty alternative is dropped
    assert_eq!(
        op(&b, "get_thing").security,
        vec![vec!["nsvc".to_string(), "nsvc:things".to_string()]]
    );
    let m = things(&b);
    let ctx = EmitCtx {
        names: &b.names,
        aliases: &b.aliases,
        crate_name: &m.crate_name,
    };
    let server = sbi_codegen::emit_server::server_rs(m, &ctx, "deadbeef").unwrap();
    for needle in [
        "const SCOPES_GET_THING: &[&[&str]] = &[&[\"nsvc\", \"nsvc:things\"]];",
        "pub fn router_with<S: ThingsService, A: ::sbi_core::serve::ScopeAuthorizer>",
        "state.authorizer.authorize(&req.headers, SCOPES_GET_THING)",
        "router_with(service, ::sbi_core::serve::AllowAll)",
    ] {
        assert!(server.contains(needle), "missing `{needle}` in:\n{server}");
    }
}
