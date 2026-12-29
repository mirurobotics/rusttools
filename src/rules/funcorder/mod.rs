// standard crates
use std::collections::{HashMap, HashSet};

// internal crates
use crate::rules::{is_allowed_on_line_or_previous, macro_args, Diagnostic, Input};

// external crates
use syn::visit::Visit;

pub const NAME: &str = "funcorder";

type FunctionKey<'a> = &'a str;

struct Function {
    name: String,
    line: usize,
    callees: HashSet<String>,
}

struct References<'a> {
    owner: Option<&'a str>,
    callees: HashSet<String>,
    locals: HashSet<String>,
}

struct Graph<'a> {
    functions: &'a [Function],
    index: HashMap<FunctionKey<'a>, Vec<&'a Function>>,
}

pub fn check(input: &Input) -> Vec<Diagnostic> {
    let lines: Vec<&str> = input.source.lines().collect();
    scopes(&input.ast.items)
        .into_iter()
        .flat_map(|items| Graph::new(&functions(items, &lines)).misplaced())
        .map(|(line, message)| Diagnostic {
            file: input.path.to_path_buf(),
            line,
            kind: NAME,
            message,
        })
        .collect()
}

fn scopes(items: &[syn::Item]) -> Vec<&[syn::Item]> {
    let nested = items.iter().filter_map(module_items).flat_map(scopes);
    std::iter::once(items).chain(nested).collect()
}

fn module_items(item: &syn::Item) -> Option<&[syn::Item]> {
    let syn::Item::Mod(module) = item else {
        return None;
    };
    let (_, items) = module.content.as_ref()?;
    Some(items.as_slice())
}

fn functions(items: &[syn::Item], lines: &[&str]) -> Vec<Function> {
    let mut functions = Vec::new();
    for item in items {
        match item {
            syn::Item::Fn(function) => {
                functions.push(Function::new(None, &function.sig, &function.block));
            }
            syn::Item::Impl(item) => functions.extend(methods(item)),
            _ => {}
        }
    }
    functions.retain(|function| !is_allowed_on_line_or_previous(lines, function.line, NAME));
    functions
}

fn methods(item: &syn::ItemImpl) -> Vec<Function> {
    let Some(name) = type_name(&item.self_ty) else {
        return Vec::new();
    };
    let owner = Some(name.as_str());
    let mut methods = Vec::new();
    for impl_item in &item.items {
        if let syn::ImplItem::Fn(method) = impl_item {
            methods.push(Function::new(owner, &method.sig, &method.block));
        }
    }
    methods
}

fn type_name(self_ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(syn::TypePath { path, .. }) = self_ty else {
        return None;
    };
    path.segments.last().map(|last| last.ident.to_string())
}

impl Function {
    fn new(owner: Option<&str>, sig: &syn::Signature, block: &syn::Block) -> Self {
        let mut references = References {
            owner,
            callees: HashSet::new(),
            locals: HashSet::new(),
        };
        references.visit_signature(sig);
        references.visit_block(block);
        Self {
            name: function_key(owner, &sig.ident),
            line: sig.fn_token.span.start().line,
            callees: references.callees,
        }
    }
}

impl<'ast> Visit<'ast> for References<'_> {
    fn visit_expr_path(&mut self, node: &'ast syn::ExprPath) {
        let name = referenced_name(self.owner, &node.path);
        if let Some(name) = name.filter(|name| !self.locals.contains(name)) {
            self.callees.insert(name);
        }
        syn::visit::visit_expr_path(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if self.owner.is_some() && is_self(&node.receiver) {
            self.callees.insert(function_key(self.owner, &node.method));
        }
        syn::visit::visit_expr_method_call(self, node);
    }

    fn visit_local(&mut self, node: &'ast syn::Local) {
        if let Some(init) = &node.init {
            self.visit_local_init(init);
        }
        self.visit_pat(&node.pat);
    }

    fn visit_expr_let(&mut self, node: &'ast syn::ExprLet) {
        self.visit_expr(&node.expr);
        self.visit_pat(&node.pat);
    }

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.visit_expr(&node.expr);
        self.scoped(|visitor| {
            visitor.visit_pat(&node.pat);
            visitor.visit_block(&node.body);
        });
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.scoped(|visitor| {
            visitor.visit_expr(&node.cond);
            visitor.visit_block(&node.then_branch);
        });
        if let Some((_, else_branch)) = &node.else_branch {
            self.visit_expr(else_branch);
        }
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.scoped(|visitor| syn::visit::visit_expr_while(visitor, node));
    }

    fn visit_arm(&mut self, node: &'ast syn::Arm) {
        self.scoped(|visitor| syn::visit::visit_arm(visitor, node));
    }

    fn visit_expr_closure(&mut self, node: &'ast syn::ExprClosure) {
        self.scoped(|visitor| syn::visit::visit_expr_closure(visitor, node));
    }

    fn visit_block(&mut self, node: &'ast syn::Block) {
        self.scoped(|visitor| syn::visit::visit_block(visitor, node));
    }

    fn visit_pat_ident(&mut self, node: &'ast syn::PatIdent) {
        self.locals.insert(node.ident.to_string());
        syn::visit::visit_pat_ident(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if let Some(args) = macro_args(node) {
            syn::visit::visit_expr(self, &args);
        }
    }
}

impl References<'_> {
    fn scoped(&mut self, visit: impl FnOnce(&mut Self)) {
        let locals = self.locals.clone();
        visit(self);
        self.locals = locals;
    }
}

fn referenced_name(owner: Option<&str>, path: &syn::Path) -> Option<String> {
    let mut segments = path.segments.iter().map(|segment| &segment.ident);
    match (segments.next(), segments.next(), segments.next()) {
        (Some(name), None, _) => Some(function_key(None, name)),
        (Some(first), Some(name), None) if first == "Self" => {
            owner.map(|owner| function_key(Some(owner), name))
        }
        _ => None,
    }
}

fn function_key(owner: Option<&str>, name: &syn::Ident) -> String {
    match owner {
        Some(owner) => format!("{owner}::{name}"),
        None => name.to_string(),
    }
}

fn is_self(expr: &syn::Expr) -> bool {
    matches!(expr, syn::Expr::Path(path) if path.path.is_ident("self"))
}

impl<'a> Graph<'a> {
    fn new(functions: &'a [Function]) -> Self {
        let mut index: HashMap<FunctionKey, Vec<&Function>> = HashMap::new();
        for function in functions {
            index
                .entry(function.name.as_str())
                .or_default()
                .push(function);
        }
        Self { functions, index }
    }

    fn misplaced(&self) -> Vec<(usize, String)> {
        self.functions
            .iter()
            .filter_map(|callee| {
                let caller = self.last_caller(callee)?;
                let message = format!(
                    "function `{}` should be below its last caller `{}`",
                    callee.name, caller.name
                );
                (caller.line > callee.line).then_some((callee.line, message))
            })
            .collect()
    }

    fn last_caller(&self, callee: &Function) -> Option<&'a Function> {
        self.functions
            .iter()
            .filter(|caller| caller.callees.contains(&callee.name))
            .filter(|caller| !self.reaches(&callee.name, &caller.name, &mut HashSet::new()))
            .max_by_key(|caller| caller.line)
    }

    fn reaches(&self, from: &str, target: &str, seen: &mut HashSet<&'a str>) -> bool {
        if from == target {
            return true;
        }
        let Some((&name, functions)) = self.index.get_key_value(from) else {
            return false;
        };
        if !seen.insert(name) {
            return false;
        }
        let mut callees = functions.iter().flat_map(|function| &function.callees);
        callees.any(|next| self.reaches(next, target, seen))
    }
}

#[cfg(test)]
mod tests;
