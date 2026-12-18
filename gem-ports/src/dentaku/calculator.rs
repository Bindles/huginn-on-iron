//! Stateful calculator, dependency analysis and bulk solving.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use super::eval::{evaluate_ast, standardize, EvalContext};
use super::functions::{builtin_info, CustomFunction, FunctionCallback};
use super::lexer::{tokenize, Token, TokenKind, TokenizeOptions};
use super::parser::{parse_tokens, Ast, BinaryOp, Expr, UnaryOp};
use super::types::{DentakuError, FunctionType, Value};

#[derive(Debug, Clone)]
pub struct CalculatorOptions {
    pub case_sensitive: bool,
    pub nested_data_support: bool,
    pub raw_date_literals: bool,
    pub cache_ast: bool,
    /// Canonical function name -> aliases.
    pub aliases: HashMap<String, Vec<String>>,
}

impl Default for CalculatorOptions {
    fn default() -> Self {
        Self {
            case_sensitive: false,
            nested_data_support: true,
            raw_date_literals: true,
            cache_ast: false,
            aliases: HashMap::new(),
        }
    }
}

/// A formula calculator with memory, custom functions and optional AST cache.
pub struct Calculator {
    pub(crate) options: CalculatorOptions,
    pub(crate) memory: HashMap<String, Value>,
    pub(crate) formulas: HashMap<String, Ast>,
    pub(crate) custom_functions: HashMap<String, CustomFunction>,
    ast_cache: RefCell<HashMap<String, Ast>>,
}

impl std::fmt::Debug for Calculator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Calculator")
            .field("options", &self.options)
            .field("memory", &self.memory)
            .field("formulas", &self.formulas)
            .field("custom_functions", &self.custom_functions)
            .finish()
    }
}

impl Default for Calculator {
    fn default() -> Self {
        Self::new()
    }
}

impl Calculator {
    pub fn new() -> Self {
        Self::with_options(CalculatorOptions::default())
    }

    pub fn with_options(options: CalculatorOptions) -> Self {
        Self {
            options,
            memory: HashMap::new(),
            formulas: HashMap::new(),
            custom_functions: HashMap::new(),
            ast_cache: RefCell::new(HashMap::new()),
        }
    }

    pub fn options(&self) -> &CalculatorOptions {
        &self.options
    }

    pub fn memory(&self) -> &HashMap<String, Value> {
        &self.memory
    }

    pub fn empty(&self) -> bool {
        self.memory.is_empty() && self.formulas.is_empty()
    }

    pub fn standardize(&self, key: &str) -> String {
        standardize(key, self.options.case_sensitive)
    }

    /// Store one value in the calculator's memory.
    pub fn store(&mut self, key: &str, value: Value) -> &mut Self {
        let key = self.standardize(key);
        self.memory.insert(key, value);
        self
    }

    pub fn store_many(&mut self, pairs: impl IntoIterator<Item = (String, Value)>) -> &mut Self {
        for (key, value) in pairs {
            let key = self.standardize(&key);
            self.memory.insert(key, value);
        }
        self
    }

    /// Alias for [`Calculator::store`], matching Dentaku's `bind`.
    pub fn bind(&mut self, key: &str, value: Value) -> &mut Self {
        self.store(key, value)
    }

    /// Store a parsed formula under a variable name.
    pub fn store_formula(&mut self, key: &str, formula: &str) -> Result<&mut Self, DentakuError> {
        let ast = self.ast(formula)?;
        let key = self.standardize(key);
        self.memory.remove(&key);
        self.formulas.insert(key, ast);
        Ok(self)
    }

    pub fn clear(&mut self) {
        self.memory.clear();
        self.formulas.clear();
    }

    /// Clear every cached AST.
    pub fn clear_cache(&self) {
        self.ast_cache.borrow_mut().clear();
    }

    /// Clear one cached expression.
    pub fn clear_cache_entry(&self, expression: &str) {
        self.ast_cache.borrow_mut().remove(expression);
    }

    pub fn tokenize(&self, expression: &str) -> Result<Vec<Token>, DentakuError> {
        tokenize(expression, &self.tokenize_options())
    }

    fn tokenize_options(&self) -> TokenizeOptions {
        TokenizeOptions {
            raw_date_literals: self.options.raw_date_literals,
            aliases: self.options.aliases.clone(),
        }
    }

    pub fn ast(&self, expression: &str) -> Result<Ast, DentakuError> {
        if self.options.cache_ast {
            if let Some(cached) = self.ast_cache.borrow().get(expression) {
                return Ok(cached.clone());
            }
        }
        let tokens = self.tokenize(expression)?;
        let ast = parse_tokens(&tokens, self.options.case_sensitive, &self.custom_functions)?;
        if self.options.cache_ast {
            self.ast_cache
                .borrow_mut()
                .insert(expression.to_string(), ast.clone());
        }
        Ok(ast)
    }

    /// Evaluate strictly. Any error, including unbound variables, is returned.
    pub fn evaluate(
        &self,
        expression: &str,
        data: &HashMap<String, Value>,
    ) -> Result<Value, DentakuError> {
        let ast = self.ast(expression)?;
        self.evaluate_ast(&ast, data)
    }

    /// Ruby-style permissive evaluation: `None` on any error.
    pub fn evaluate_lenient(
        &self,
        expression: &str,
        data: &HashMap<String, Value>,
    ) -> Option<Value> {
        let ast = self.ast(expression).ok()?;
        let mut context = EvalContext::new(self, data, false);
        context.eval_expr(&ast.expr).ok()
    }

    pub fn evaluate_number(
        &self,
        expression: &str,
        data: &HashMap<String, Value>,
    ) -> Result<f64, DentakuError> {
        match self.evaluate(expression, data)? {
            Value::Number(number) => Ok(number),
            other => Err(super::types::type_error(format!(
                "formula returned {}, expected a number",
                super::types::value_type_name(&other)
            ))),
        }
    }

    /// Evaluate a parsed AST strictly.
    pub fn evaluate_ast(
        &self,
        ast: &Ast,
        data: &HashMap<String, Value>,
    ) -> Result<Value, DentakuError> {
        let dependencies = self.dependencies_ast(ast, data)?;
        if !dependencies.is_empty() {
            return Err(unbound_error(dependencies));
        }
        evaluate_ast(self, ast, data)
    }

    pub fn evaluate_ast_lenient(&self, ast: &Ast, data: &HashMap<String, Value>) -> Option<Value> {
        let mut context = EvalContext::new(self, data, false);
        context.eval_expr(&ast.expr).ok()
    }

    /// Identifiers that still need values, taking short-circuit guards and
    /// stored memory/formulas into account.
    pub fn dependencies(
        &self,
        expression: &str,
        context: &HashMap<String, Value>,
    ) -> Result<Vec<String>, DentakuError> {
        let ast = self.ast(expression)?;
        self.dependencies_ast(&ast, context)
    }

    pub fn dependencies_ast(
        &self,
        ast: &Ast,
        context: &HashMap<String, Value>,
    ) -> Result<Vec<String>, DentakuError> {
        let mut eval_context = EvalContext::new(self, context, true);
        let deps = dependencies_expr(&mut eval_context, &ast.expr, &[])?;
        Ok(unique(deps))
    }

    /// Every identifier the formula can reference, ignoring memory, branching
    /// and function execution.
    pub fn identifiers(&self, expression: &str) -> Result<Vec<String>, DentakuError> {
        let ast = self.ast(expression)?;
        Ok(self.identifiers_ast(&ast))
    }

    pub fn identifiers_ast(&self, ast: &Ast) -> Vec<String> {
        let mut out = Vec::new();
        collect_identifiers(&ast.expr, &[], &mut out);
        unique(out)
    }

    /// Render an expression as human-readable English.
    pub fn humanize(
        &self,
        expression: &str,
        values: &HashMap<String, Value>,
    ) -> Result<String, DentakuError> {
        Ok(self.ast(expression)?.humanize(values))
    }

    /// Render an expression back to a canonical formula string.
    pub fn print(&self, expression: &str) -> Result<String, DentakuError> {
        Ok(self.ast(expression)?.to_formula_string())
    }

    /// Register a custom variadic function overriding any built-in of the same name.
    pub fn add_function<F>(
        &mut self,
        name: &str,
        return_type: FunctionType,
        implementation: F,
    ) -> &mut Self
    where
        F: Fn(&[Value]) -> Result<Value, DentakuError> + Send + Sync + 'static,
    {
        self.add_function_with_arity(name, return_type, 0, None, implementation)
    }

    pub fn add_function_with_arity<F>(
        &mut self,
        name: &str,
        return_type: FunctionType,
        min_args: usize,
        max_args: Option<usize>,
        implementation: F,
    ) -> &mut Self
    where
        F: Fn(&[Value]) -> Result<Value, DentakuError> + Send + Sync + 'static,
    {
        self.add_function_full(name, return_type, min_args, max_args, false, implementation)
    }

    pub fn add_volatile_function<F>(
        &mut self,
        name: &str,
        return_type: FunctionType,
        min_args: usize,
        max_args: Option<usize>,
        implementation: F,
    ) -> &mut Self
    where
        F: Fn(&[Value]) -> Result<Value, DentakuError> + Send + Sync + 'static,
    {
        self.add_function_full(name, return_type, min_args, max_args, true, implementation)
    }

    pub fn add_function_full<F>(
        &mut self,
        name: &str,
        return_type: FunctionType,
        min_args: usize,
        max_args: Option<usize>,
        volatile: bool,
        implementation: F,
    ) -> &mut Self
    where
        F: Fn(&[Value]) -> Result<Value, DentakuError> + Send + Sync + 'static,
    {
        let callback: FunctionCallback = std::sync::Arc::new(implementation);
        self.add_callback(
            name,
            CustomFunction {
                return_type,
                min_args,
                max_args,
                volatile,
                callback,
            },
        )
    }

    pub fn add_callback(&mut self, name: &str, function: CustomFunction) -> &mut Self {
        self.custom_functions.insert(name.to_lowercase(), function);
        self.clear_cache();
        self
    }

    /// Resolve formulas in dependency order and return values with their input keys.
    pub fn solve(
        &mut self,
        formulas: &HashMap<String, String>,
    ) -> Result<Vec<(String, Value)>, DentakuError> {
        self.solve_inner(formulas, true)
    }

    /// Lenient bulk solve: failed or cyclic formulas become [`Value::Undefined`].
    pub fn solve_lenient(&mut self, formulas: &HashMap<String, String>) -> Vec<(String, Value)> {
        self.solve_inner(formulas, false).unwrap_or_default()
    }

    fn solve_inner(
        &mut self,
        formulas: &HashMap<String, String>,
        strict: bool,
    ) -> Result<Vec<(String, Value)>, DentakuError> {
        let mut entries: Vec<(String, String, Ast)> = Vec::new();
        // Stable input order makes results deterministic even though the caller
        // passes a HashMap.
        let mut raw: Vec<(&String, &String)> = formulas.iter().collect();
        raw.sort_by(|a, b| a.0.cmp(b.0));
        for (original, expression) in raw {
            let canonical = self.standardize(original);
            let ast = match self.ast(expression) {
                Ok(ast) => ast,
                Err(error) if strict => return Err(error),
                Err(_) => Ast::new(Expr::Literal(Value::Undefined)),
            };
            entries.push((original.clone(), canonical, ast));
        }
        let canonical_map: HashMap<String, String> = entries
            .iter()
            .map(|(original, canonical, _)| (canonical.clone(), original.clone()))
            .collect();
        let keys: HashSet<String> = canonical_map.keys().cloned().collect();

        let empty = HashMap::new();
        let mut without_memory = EvalContext::new(self, &empty, true);
        without_memory.values.clear();
        let mut with_memory = EvalContext::new(self, &empty, true);

        let mut visible_graph: HashMap<String, Vec<String>> = HashMap::new();
        let mut all_deps: HashMap<String, Vec<String>> = HashMap::new();
        for (_, canonical, ast) in &entries {
            let all = dependencies_expr(&mut without_memory, &ast.expr, &[])?;
            let all: Vec<String> = all.into_iter().map(|dep| self.standardize(&dep)).collect();
            let visible = dependencies_expr(&mut with_memory, &ast.expr, &[])?;
            let mut edges: Vec<String> = visible
                .into_iter()
                .map(|dep| self.standardize(&dep))
                .filter(|dep| keys.contains(dep))
                .collect();
            dedup_in_place(&mut edges);
            all_deps.insert(canonical.clone(), all);
            visible_graph.insert(canonical.clone(), edges);
        }

        // Hidden edges are dependencies masked by stored memory. Add them to
        // an ordering graph, then drop every hidden edge that belongs to a
        // cycle; the stored value breaks those cycles, as in Dentaku's solver.
        let mut hidden_edges: HashMap<String, Vec<String>> = HashMap::new();
        let mut with_hidden = visible_graph.clone();
        for (_, canonical, _) in &entries {
            let visible: HashSet<String> = visible_graph
                .get(canonical)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .collect();
            let hidden: Vec<String> = all_deps
                .get(canonical)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|dep| keys.contains(dep) && dep != canonical && !visible.contains(dep))
                .collect();
            for dep in &hidden {
                with_hidden
                    .entry(canonical.clone())
                    .or_default()
                    .push(dep.clone());
            }
            hidden_edges.insert(canonical.clone(), hidden);
        }
        let mut graph = visible_graph;
        for (_, canonical, _) in &entries {
            for dep in hidden_edges.get(canonical).cloned().unwrap_or_default() {
                if !reaches(&with_hidden, &dep, canonical) {
                    graph.entry(canonical.clone()).or_default().push(dep);
                }
            }
        }

        let mut state: HashMap<String, u8> = HashMap::new();
        let mut order = Vec::new();
        let mut stack = Vec::new();
        for (_, canonical, _) in &entries {
            if visit(canonical, &graph, &mut state, &mut order, &mut stack).is_err() {
                if strict {
                    return Err(DentakuError::CyclicDependency(stack));
                }
                return Ok(entries
                    .iter()
                    .map(|(original, canonical, _)| {
                        (
                            original.clone(),
                            self.memory
                                .get(canonical)
                                .cloned()
                                .unwrap_or(Value::Undefined),
                        )
                    })
                    .collect());
            }
        }

        let mut working = self.memory.clone();
        let ast_by_key: HashMap<String, Ast> = entries
            .iter()
            .map(|(_, canonical, ast)| (canonical.clone(), ast.clone()))
            .collect();
        let mut solved: HashMap<String, Value> = HashMap::new();
        for canonical in order {
            let Some(ast) = ast_by_key.get(&canonical) else {
                continue;
            };
            let mut context = EvalContext::new(self, &empty, strict);
            context.values = working.clone();
            match context.eval_expr(&ast.expr) {
                Ok(value) => {
                    solved.insert(canonical.clone(), value.clone());
                    working.insert(canonical, value);
                }
                Err(error) => {
                    if strict {
                        return Err(error);
                    }
                    let fallback = self
                        .memory
                        .get(&canonical)
                        .cloned()
                        .unwrap_or(Value::Undefined);
                    solved.insert(canonical.clone(), fallback.clone());
                    working.insert(canonical, fallback);
                }
            }
        }
        let mut results = Vec::new();
        for (original, canonical, _) in entries {
            if let Some(value) = solved.get(&canonical) {
                results.push((original, value.clone()));
            }
        }
        Ok(results)
    }
}

fn unbound_error(mut dependencies: Vec<String>) -> DentakuError {
    dedup_in_place(&mut dependencies);
    if dependencies.len() == 1 {
        DentakuError::UnknownVariable(dependencies.remove(0))
    } else {
        DentakuError::UnboundVariables(dependencies)
    }
}

fn unique(values: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for value in values {
        if seen.insert(value.clone()) {
            out.push(value);
        }
    }
    out
}

fn dedup_in_place(values: &mut Vec<String>) {
    let mut seen = HashSet::new();
    values.retain(|value| seen.insert(value.clone()));
}

fn reaches(graph: &HashMap<String, Vec<String>>, from: &str, target: &str) -> bool {
    let mut stack = vec![from.to_string()];
    let mut seen = HashSet::new();
    while let Some(node) = stack.pop() {
        if node == target {
            return true;
        }
        if !seen.insert(node.clone()) {
            continue;
        }
        if let Some(edges) = graph.get(&node) {
            for edge in edges {
                stack.push(edge.clone());
            }
        }
    }
    false
}

fn visit(
    node: &str,
    graph: &HashMap<String, Vec<String>>,
    state: &mut HashMap<String, u8>,
    order: &mut Vec<String>,
    stack: &mut Vec<String>,
) -> Result<(), ()> {
    match state.get(node).copied().unwrap_or(0) {
        2 => return Ok(()),
        1 => {
            stack.push(node.to_string());
            return Err(());
        }
        _ => {}
    }
    state.insert(node.to_string(), 1);
    stack.push(node.to_string());
    if let Some(edges) = graph.get(node) {
        for edge in edges {
            visit(edge, graph, state, order, stack)?;
        }
    }
    stack.pop();
    state.insert(node.to_string(), 2);
    order.push(node.to_string());
    Ok(())
}

fn is_loop_variable(name: &str, loop_vars: &[String]) -> bool {
    loop_vars.iter().any(|variable| {
        name == variable
            || name
                .strip_prefix(variable.as_str())
                .is_some_and(|rest| rest.starts_with('.'))
    })
}

fn expr_is_pure(expr: &Expr, calculator: &Calculator) -> bool {
    match expr {
        Expr::Literal(_) | Expr::Identifier(_) => true,
        Expr::Unary { expr, .. } => expr_is_pure(expr, calculator),
        Expr::Binary { left, right, .. } => {
            expr_is_pure(left, calculator) && expr_is_pure(right, calculator)
        }
        Expr::Array(items) => items.iter().all(|item| expr_is_pure(item, calculator)),
        Expr::Access { target, index } => {
            expr_is_pure(target, calculator) && expr_is_pure(index, calculator)
        }
        Expr::Member { target, .. } => expr_is_pure(target, calculator),
        Expr::Case {
            switch,
            branches,
            else_expr,
        } => {
            expr_is_pure(switch, calculator)
                && branches.iter().all(|(when, then)| {
                    expr_is_pure(when, calculator) && expr_is_pure(then, calculator)
                })
                && else_expr
                    .as_ref()
                    .is_none_or(|other| expr_is_pure(other, calculator))
        }
        Expr::Function { name, args } => {
            if calculator
                .custom_functions
                .get(name)
                .is_some_and(|function| function.volatile)
            {
                return false;
            }
            args.iter().all(|arg| expr_is_pure(arg, calculator))
        }
    }
}

fn dependencies_expr(
    ctx: &mut EvalContext<'_>,
    expr: &Expr,
    loop_vars: &[String],
) -> Result<Vec<String>, DentakuError> {
    match expr {
        Expr::Literal(_) => Ok(Vec::new()),
        Expr::Identifier(name) => {
            if is_loop_variable(name, loop_vars) {
                return Ok(Vec::new());
            }
            if ctx.lookup_value(name).is_some() {
                return Ok(Vec::new());
            }
            if let Some(ast) = ctx.calculator.formulas.get(name).cloned() {
                if ctx.resolving.iter().any(|active| active == name) {
                    return Ok(Vec::new());
                }
                ctx.resolving.push(name.clone());
                let result = dependencies_expr(ctx, &ast.expr, loop_vars);
                ctx.resolving.pop();
                return result;
            }
            Ok(vec![name.clone()])
        }
        Expr::Unary { expr, .. } => dependencies_expr(ctx, expr, loop_vars),
        Expr::Binary { op, left, right } => {
            let left_deps = dependencies_expr(ctx, left, loop_vars)?;
            let right_deps = dependencies_expr(ctx, right, loop_vars)?;
            if matches!(op, BinaryOp::And | BinaryOp::Or) {
                let left_known = left_deps.is_empty() && expr_is_pure(left, ctx.calculator);
                let left_value = if left_known {
                    ctx.eval_expr(left).ok()
                } else {
                    None
                };
                if let Some(value) = left_value {
                    let flag = value.is_truthy();
                    let decisive = (matches!(op, BinaryOp::And) && !flag)
                        || (matches!(op, BinaryOp::Or) && flag);
                    if decisive {
                        return Ok(Vec::new());
                    }
                    return Ok(right_deps);
                }
                if right_deps.is_empty() && expr_is_pure(right, ctx.calculator) {
                    if let Ok(value) = ctx.eval_expr(right) {
                        let flag = value.is_truthy();
                        let decisive = matches!(op, BinaryOp::And) && !flag
                            || matches!(op, BinaryOp::Or) && flag;
                        if decisive && expr_is_pure(left, ctx.calculator) {
                            return Ok(Vec::new());
                        }
                    }
                }
                Ok(union_deps(left_deps, right_deps))
            } else {
                Ok(union_deps(left_deps, right_deps))
            }
        }
        Expr::Array(items) => {
            let mut out = Vec::new();
            for item in items {
                out.extend(dependencies_expr(ctx, item, loop_vars)?);
            }
            Ok(out)
        }
        Expr::Access { target, index } => {
            let mut out = dependencies_expr(ctx, target, loop_vars)?;
            out.extend(dependencies_expr(ctx, index, loop_vars)?);
            Ok(out)
        }
        Expr::Member { target, .. } => dependencies_expr(ctx, target, loop_vars),
        Expr::Case {
            switch,
            branches,
            else_expr,
        } => {
            let pure = expr_is_pure(switch, ctx.calculator)
                && branches
                    .iter()
                    .all(|(when, _)| expr_is_pure(when, ctx.calculator));
            if !pure {
                return all_case_dependencies(ctx, switch, branches, else_expr, loop_vars);
            }
            let switch_deps = dependencies_expr(ctx, switch, loop_vars)?;
            if !switch_deps.is_empty() {
                return all_case_dependencies(ctx, switch, branches, else_expr, loop_vars);
            }
            let Ok(switch_value) = ctx.eval_expr(switch) else {
                return all_case_dependencies(ctx, switch, branches, else_expr, loop_vars);
            };
            for (when, then) in branches {
                let Ok(candidate) = ctx.eval_expr(when) else {
                    return all_case_dependencies(ctx, switch, branches, else_expr, loop_vars);
                };
                if super::types::value_eq(&candidate, &switch_value) {
                    return dependencies_expr(ctx, then, loop_vars);
                }
            }
            if let Some(otherwise) = else_expr {
                dependencies_expr(ctx, otherwise, loop_vars)
            } else {
                all_case_dependencies(ctx, switch, branches, else_expr, loop_vars)
            }
        }
        Expr::Function { name, args } => match name.as_str() {
            "if" => {
                let predicate_deps = dependencies_expr(ctx, &args[0], loop_vars)?;
                let predicate_pure = expr_is_pure(&args[0], ctx.calculator);
                if !predicate_deps.is_empty() || !predicate_pure {
                    return all_if_dependencies(ctx, args, loop_vars, predicate_deps);
                }
                match ctx.eval_expr(&args[0]) {
                    Ok(value) => {
                        if value.is_truthy() {
                            dependencies_expr(ctx, &args[1], loop_vars)
                        } else {
                            dependencies_expr(ctx, &args[2], loop_vars)
                        }
                    }
                    Err(_) => all_if_dependencies(ctx, args, loop_vars, predicate_deps),
                }
            }
            "and" | "or" | "xor" => {
                let mut out = Vec::new();
                for arg in args {
                    out.extend(dependencies_expr(ctx, arg, loop_vars)?);
                }
                Ok(out)
            }
            "all" | "any" | "filter" | "map" => {
                let mut out = dependencies_expr(ctx, &args[0], loop_vars)?;
                let loop_name = identifier_name(&args[1]);
                let mut inner_loops = loop_vars.to_vec();
                inner_loops.push(loop_name);
                out.extend(dependencies_expr(ctx, &args[2], &inner_loops)?);
                Ok(out)
            }
            "reduce" => {
                let mut out = dependencies_expr(ctx, &args[0], loop_vars)?;
                let memo = identifier_name(&args[1]);
                let item = identifier_name(&args[2]);
                let mut inner_loops = loop_vars.to_vec();
                inner_loops.push(memo);
                inner_loops.push(item);
                out.extend(dependencies_expr(ctx, &args[3], &inner_loops)?);
                if args.len() == 5 {
                    out.extend(dependencies_expr(ctx, &args[4], loop_vars)?);
                }
                Ok(out)
            }
            "pluck" => {
                let mut out = dependencies_expr(ctx, &args[0], loop_vars)?;
                if args.len() == 3 {
                    out.extend(dependencies_expr(ctx, &args[2], loop_vars)?);
                }
                Ok(out)
            }
            "duration" => dependencies_expr(ctx, &args[0], loop_vars),
            "switch" => {
                let mut out = Vec::new();
                for arg in args {
                    out.extend(dependencies_expr(ctx, arg, loop_vars)?);
                }
                Ok(out)
            }
            _ => {
                let mut out = Vec::new();
                for arg in args {
                    out.extend(dependencies_expr(ctx, arg, loop_vars)?);
                }
                Ok(out)
            }
        },
    }
}

fn all_if_dependencies(
    ctx: &mut EvalContext<'_>,
    args: &[Expr],
    loop_vars: &[String],
    mut out: Vec<String>,
) -> Result<Vec<String>, DentakuError> {
    out.extend(dependencies_expr(ctx, &args[1], loop_vars)?);
    out.extend(dependencies_expr(ctx, &args[2], loop_vars)?);
    Ok(out)
}

fn all_case_dependencies(
    ctx: &mut EvalContext<'_>,
    switch: &Expr,
    branches: &[(Expr, Expr)],
    else_expr: &Option<Box<Expr>>,
    loop_vars: &[String],
) -> Result<Vec<String>, DentakuError> {
    let mut out = dependencies_expr(ctx, switch, loop_vars)?;
    for (when, then) in branches {
        out.extend(dependencies_expr(ctx, when, loop_vars)?);
        out.extend(dependencies_expr(ctx, then, loop_vars)?);
    }
    if let Some(otherwise) = else_expr {
        out.extend(dependencies_expr(ctx, otherwise, loop_vars)?);
    }
    Ok(out)
}

fn identifier_name(expr: &Expr) -> String {
    match expr {
        Expr::Identifier(name) => name.clone(),
        _ => String::new(),
    }
}

fn union_deps(mut left: Vec<String>, right: Vec<String>) -> Vec<String> {
    left.extend(right);
    unique(left)
}

fn collect_identifiers(expr: &Expr, loop_vars: &[String], out: &mut Vec<String>) {
    match expr {
        Expr::Literal(_) => {}
        Expr::Identifier(name) => {
            if !is_loop_variable(name, loop_vars) {
                out.push(name.clone());
            }
        }
        Expr::Unary { expr, .. } => collect_identifiers(expr, loop_vars, out),
        Expr::Binary { left, right, .. } => {
            collect_identifiers(left, loop_vars, out);
            collect_identifiers(right, loop_vars, out);
        }
        Expr::Array(items) => {
            for item in items {
                collect_identifiers(item, loop_vars, out);
            }
        }
        Expr::Access { target, index } => {
            collect_identifiers(target, loop_vars, out);
            collect_identifiers(index, loop_vars, out);
        }
        Expr::Member { target, .. } => collect_identifiers(target, loop_vars, out),
        Expr::Case {
            switch,
            branches,
            else_expr,
        } => {
            collect_identifiers(switch, loop_vars, out);
            for (when, then) in branches {
                collect_identifiers(when, loop_vars, out);
                collect_identifiers(then, loop_vars, out);
            }
            if let Some(otherwise) = else_expr {
                collect_identifiers(otherwise, loop_vars, out);
            }
        }
        Expr::Function { name, args } => match name.as_str() {
            "all" | "any" | "filter" | "map" => {
                collect_identifiers(&args[0], loop_vars, out);
                let mut inner_loops = loop_vars.to_vec();
                inner_loops.push(identifier_name(&args[1]));
                collect_identifiers(&args[2], &inner_loops, out);
            }
            "reduce" => {
                collect_identifiers(&args[0], loop_vars, out);
                let mut inner_loops = loop_vars.to_vec();
                inner_loops.push(identifier_name(&args[1]));
                inner_loops.push(identifier_name(&args[2]));
                collect_identifiers(&args[3], &inner_loops, out);
                if args.len() == 5 {
                    collect_identifiers(&args[4], loop_vars, out);
                }
            }
            "pluck" => {
                collect_identifiers(&args[0], loop_vars, out);
                if args.len() == 3 {
                    collect_identifiers(&args[2], loop_vars, out);
                }
            }
            "duration" => collect_identifiers(&args[0], loop_vars, out),
            _ => {
                for arg in args {
                    collect_identifiers(arg, loop_vars, out);
                }
            }
        },
    }
}

impl Ast {
    /// Evaluate with a default calculator.
    pub fn evaluate(&self, variables: &HashMap<String, Value>) -> Result<Value, DentakuError> {
        Calculator::new().evaluate_ast(self, variables)
    }

    pub fn evaluate_with(
        &self,
        calculator: &Calculator,
        variables: &HashMap<String, Value>,
    ) -> Result<Value, DentakuError> {
        calculator.evaluate_ast(self, variables)
    }

    pub fn dependencies(
        &self,
        variables: &HashMap<String, Value>,
    ) -> Result<Vec<String>, DentakuError> {
        Calculator::new().dependencies_ast(self, variables)
    }

    pub fn identifiers(&self) -> Vec<String> {
        let mut out = Vec::new();
        collect_identifiers(&self.expr, &[], &mut out);
        unique(out)
    }
}

/// Assert that built-in function names are known (used by tests/docs).
pub fn is_builtin_function(name: &str) -> bool {
    builtin_info(name).is_some()
}

/// Parse a token into a duration unit name when applicable.
#[allow(dead_code)]
fn token_identifier_name(kind: &TokenKind) -> Option<String> {
    match kind {
        TokenKind::Identifier(name) => Some(name.clone()),
        _ => None,
    }
}

#[allow(dead_code)]
fn unary_symbol(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Negate => "-",
        UnaryOp::Not => "NOT",
        UnaryOp::Percentage => "%",
    }
}
