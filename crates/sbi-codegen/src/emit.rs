//! IR → Rust source text for one module's `types.rs`.
//!
//! Generated code uses fully-qualified paths (`::std::…`, `::serde::…`) everywhere so that a schema
//! named `Option`, `String`, `Serialize`, … cannot shadow what the generated code relies on.

use std::collections::HashMap;
use std::fmt::Write as _;

use anyhow::{Context, Result};

use crate::ir::{Field, Item, Kind, Module, Prim, Ty, TypeId, Variant};
use crate::lower::Names;

#[derive(Debug)]
pub struct EmitCtx<'a> {
    pub names: &'a Names,
    /// Alias items: used to see through `type XRm = Nullable<X>` when attributing fields.
    pub aliases: &'a HashMap<TypeId, Ty>,
    pub crate_name: &'a str,
}

impl EmitCtx<'_> {
    fn path(&self, id: &TypeId) -> String {
        let m = &self.names.modules[&id.file];
        let prefix = if m.crate_name == self.crate_name {
            "crate".to_string()
        } else {
            format!("::{}", m.crate_name.replace('-', "_"))
        };
        format!("{prefix}::{}::types::{}", m.ident, id.name)
    }

    pub fn ty(&self, ty: &Ty) -> String {
        match ty {
            Ty::Prim(p) => match p {
                Prim::String => "::std::string::String",
                Prim::I32 => "i32",
                Prim::I64 => "i64",
                Prim::F32 => "f32",
                Prim::F64 => "f64",
                Prim::Bool => "bool",
                Prim::Json => "::serde_json::Value",
                Prim::Unit => "()",
                Prim::Binary => "::std::vec::Vec<u8>",
            }
            .to_string(),
            Ty::Named(id) => self.path(id),
            Ty::Vec(t) => format!("::std::vec::Vec<{}>", self.ty(t)),
            Ty::Map(t) => format!(
                "::std::collections::HashMap<::std::string::String, {}>",
                self.ty(t)
            ),
            Ty::Nullable(t) => format!("::sbi_core::Nullable<{}>", self.ty(t)),
            Ty::Ext(t) => format!("::sbi_core::ExtEnum<{}>", self.ty(t)),
            Ty::Boxed(t) => format!("::std::boxed::Box<{}>", self.ty(t)),
        }
    }

    fn is_nullable(&self, ty: &Ty) -> bool {
        let mut cur = ty;
        for _ in 0..32 {
            match cur {
                Ty::Nullable(_) => return true,
                Ty::Named(id) => match self.aliases.get(id) {
                    Some(t) => cur = t,
                    None => return false,
                },
                _ => return false,
            }
        }
        false
    }
}

fn doc(out: &mut String, indent: &str, text: Option<&str>) {
    let Some(text) = text else { return };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            let _ = writeln!(out, "{indent}///");
        } else {
            let _ = writeln!(out, "{indent}/// {line}");
        }
    }
}

fn field(out: &mut String, f: &Field, ctx: &EmitCtx) {
    doc(out, "    ", f.doc.as_deref());
    let base = ctx.ty(&f.ty);
    let mut attrs: Vec<String> = Vec::new();
    let ty = if f.flatten {
        attrs.push("flatten".into());
        base
    } else {
        if f.json != f.ident {
            attrs.push(format!("rename = {:?}", f.json));
        }
        if f.required {
            if f.nullable && !ctx.is_nullable(&f.ty) {
                format!("::std::option::Option<{base}>")
            } else {
                base
            }
        } else {
            attrs.push("default".into());
            attrs.push("skip_serializing_if = \"::std::option::Option::is_none\"".into());
            if ctx.is_nullable(&f.ty) {
                attrs.push("with = \"::sbi_core::nullable::field\"".into());
            }
            format!("::std::option::Option<{base}>")
        }
    };
    if !attrs.is_empty() {
        let _ = writeln!(out, "    #[serde({})]", attrs.join(", "));
    }
    let _ = writeln!(out, "    pub {}: {ty},", f.ident);
}

fn item(out: &mut String, it: &Item, ctx: &EmitCtx) {
    doc(out, "", it.doc.as_deref());
    match &it.kind {
        Kind::Struct(fields) => {
            let _ = writeln!(
                out,
                "#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]"
            );
            let _ = writeln!(out, "pub struct {} {{", it.name);
            for f in fields {
                field(out, f, ctx);
            }
            let _ = writeln!(out, "}}\n");
        }
        Kind::StringEnum(vs) => {
            let _ = writeln!(
                out,
                "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ::serde::Serialize, ::serde::Deserialize)]"
            );
            let _ = writeln!(out, "pub enum {} {{", it.name);
            for v in vs {
                let _ = writeln!(out, "    #[serde(rename = {:?})]\n    {},", v.json, v.ident);
            }
            let _ = writeln!(out, "}}\n");
        }
        Kind::Union(vs) if vs.is_empty() => {
            let _ = writeln!(out, "pub type {} = ::serde_json::Value;\n", it.name);
        }
        Kind::Union(vs) => {
            let _ = writeln!(
                out,
                "#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]"
            );
            let _ = writeln!(out, "#[serde(untagged)]");
            let _ = writeln!(out, "pub enum {} {{", it.name);
            for Variant { ident, ty, .. } in vs {
                let _ = writeln!(
                    out,
                    "    {ident}({}),",
                    ctx.ty(ty.as_ref().expect("union variant has a type"))
                );
            }
            let _ = writeln!(out, "}}\n");
        }
        Kind::Alias(t) => {
            let _ = writeln!(out, "pub type {} = {};\n", it.name, ctx.ty(t));
        }
    }
}

/// Source of `<module>/types.rs`. Parsed with `syn` so that a syntax error in generated code fails here,
/// with a line number, instead of later in rustc. Formatting is done once, over the final files, by
/// [`rustfmt`].
pub fn types_rs(m: &Module, ctx: &EmitCtx, commit: &str) -> Result<String> {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Data types of `{}` (module `{}`).",
        m.file, m.ident
    );
    let _ = writeln!(out, "//!");
    let _ = writeln!(
        out,
        "//! @generated by sbi-codegen from `{}` (3GPP 5G_APIs commit `{commit}`). DO NOT EDIT.\n",
        m.file
    );
    for it in &m.items {
        item(&mut out, it, ctx);
    }
    validate(&out).with_context(|| format!("emitting {}", m.file))?;
    Ok(out)
}

/// Checks that `src` parses as a Rust file.
pub fn validate(src: &str) -> Result<()> {
    syn::parse_file(src).map(drop).map_err(|e| {
        let at = e.span().start();
        let line = src.lines().nth(at.line.saturating_sub(1)).unwrap_or("");
        anyhow::anyhow!(
            "generated code does not parse: {e} (line {}: `{line}`)",
            at.line
        )
    })
}

/// Formats Rust source with the workspace's pinned `rustfmt` (settings from `rustfmt.toml`), so that
/// `cargo fmt --check` accepts generated files and `cargo xtask check` is stable.
pub fn rustfmt(src: &str, config_dir: &std::path::Path) -> Result<String> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut child = Command::new("rustfmt")
        .current_dir(config_dir)
        .args(["--edition", "2024"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running rustfmt (is it installed? `rustup component add rustfmt`)")?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    let input = src.to_string();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let out = child.wait_with_output()?;
    writer
        .join()
        .expect("writer thread")
        .context("feeding rustfmt")?;
    anyhow::ensure!(
        out.status.success(),
        "rustfmt failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?)
}
