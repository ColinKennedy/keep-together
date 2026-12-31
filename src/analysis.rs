use ruff_python_ast::{
    Expr, ExprContext, Stmt,
    visitor::{self, Visitor},
};
use ruff_text_size::{Ranged, TextSize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Usage<'a> {
    reads: usize,
    writes: usize,
    fields: Vec<&'a str>,
    calls: Vec<Edge<'a>>,
}
#[derive(Clone, Copy)]
struct Edge<'a> {
    target: &'a str,
    at: TextSize,
    index: usize,
    arity: usize,
}

struct Group<'a> {
    at: TextSize,
    names: Vec<&'a str>,
    unpacked: bool,
}

#[derive(Default)]
struct Function<'a> {
    params: Vec<&'a str>,
    usage: BTreeMap<&'a str, Usage<'a>>,
    groups: Vec<Group<'a>>,
    ambiguous: bool,
}

fn name(expr: &Expr) -> Option<&str> {
    if let Expr::Name(n) = expr {
        Some(n.id.as_str())
    } else {
        None
    }
}

impl<'a> Visitor<'a> for Function<'a> {
    fn visit_stmt(&mut self, s: &'a Stmt) {
        match s {
            Stmt::FunctionDef(_)
            | Stmt::ClassDef(_)
            | Stmt::Import(_)
            | Stmt::ImportFrom(_)
            | Stmt::Global(_)
            | Stmt::Nonlocal(_)
            | Stmt::Match(_)
            | Stmt::Try(_) => {
                self.ambiguous = true;
                return;
            }
            Stmt::Assign(a) if matches!(a.value.as_ref(), Expr::Call(_)) => {
                if let [Expr::Tuple(t)] = a.targets.as_slice()
                    && t.elts.len() >= 3
                    && let Some(names) = t.elts.iter().map(name).collect::<Option<Vec<_>>>()
                {
                    self.groups.push(Group {
                        at: s.start(),
                        names,
                        unpacked: true,
                    });
                }
            }
            _ => {}
        }
        visitor::walk_stmt(self, s);
    }
    fn visit_expr(&mut self, e: &'a Expr) {
        match e {
            Expr::Lambda(_) => self.ambiguous = true,
            Expr::Name(n) => {
                let u = self.usage.entry(n.id.as_str()).or_default();
                if n.ctx == ExprContext::Load {
                    u.reads += 1;
                } else {
                    u.writes += 1;
                }
            }
            Expr::Attribute(a) if a.ctx == ExprContext::Load => {
                if let Some(n) = name(&a.value) {
                    self.usage
                        .entry(n)
                        .or_default()
                        .fields
                        .push(a.attr.as_str());
                }
            }
            Expr::Call(c) => {
                if let Expr::Attribute(a) = c.func.as_ref()
                    && name(&a.value).is_some()
                {
                    // A method may depend on more state than a field read reveals.
                    self.usage.entry(name(&a.value).unwrap()).or_default().reads += 1;
                }
                let args = &c.arguments.args;
                if let Some(target) = name(&c.func)
                    && target.starts_with('_')
                    && !target.starts_with("__")
                    && c.arguments.keywords.is_empty()
                    && !args.iter().any(|a| matches!(a, Expr::Starred(_)))
                {
                    for (index, arg) in args.iter().enumerate() {
                        if let Some(n) = name(arg) {
                            self.usage.entry(n).or_default().calls.push(Edge {
                                target,
                                at: e.start(),
                                index,
                                arity: args.len(),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
        visitor::walk_expr(self, e);
    }
}

// Adjacent parameters form a candidate only when all reads travel together.
// Break the run at any independent use, reordering or reassignment.
impl<'a> Function<'a> {
    fn parameter_groups(&mut self, at: TextSize) {
        let adjacent = |left: &&str, right: &&str| {
            let Some((a, b)) = self.usage.get(left).zip(self.usage.get(right)) else {
                return false;
            };
            let forwarded = |u: &Usage| u.writes == 0 && u.reads >= 2 && u.calls.len() == u.reads;
            forwarded(a)
                && forwarded(b)
                && a.calls.len() == b.calls.len()
                && a.calls
                    .iter()
                    .zip(&b.calls)
                    .all(|(x, y)| x.at == y.at && x.index + 1 == y.index)
        };
        for run in self.params.chunk_by(adjacent).filter(|run| run.len() >= 3) {
            self.groups.push(Group {
                at,
                names: run.to_vec(),
                unpacked: false,
            });
        }
    }
}

type Index<'a> = BTreeMap<&'a str, Function<'a>>;

fn resolve<'a>(
    index: &'a Index<'a>,
    caller: &Function,
    edge: Edge<'a>,
) -> Option<(&'a Function<'a>, &'a Usage<'a>)> {
    if caller.params.contains(&edge.target) || caller.usage.get(edge.target)?.writes != 0 {
        return None;
    }
    let callee = index.get(edge.target)?;
    if callee.params.len() != edge.arity {
        return None;
    }
    let usage = callee.usage.get(callee.params[edge.index])?;
    (usage.writes == 0 && usage.reads > 0).then_some((callee, usage))
}

struct Evidence<'a> {
    lines: Vec<usize>,
    index: Index<'a>,
}
impl<'a> Evidence<'a> {
    fn line(&self, at: TextSize) -> usize {
        1 + self.lines.partition_point(|&n| n < usize::from(at))
    }
    fn group(&self, f: &Function, group: &Group) -> Option<String> {
        let Group {
            at,
            names,
            unpacked,
        } = group;
        let first = f.usage.get(names[0])?;
        let consumers = first
            .calls
            .iter()
            .map(|e| e.target)
            .collect::<BTreeSet<_>>();
        if consumers.len() < 2 {
            return None;
        }
        for (offset, n) in names.iter().enumerate() {
            let u = f.usage.get(n)?;
            if u.writes != usize::from(*unpacked)
                || u.reads != first.calls.len()
                || u.calls.len() != u.reads
            {
                return None;
            }
            for (&e, start) in u.calls.iter().zip(&first.calls) {
                if e.at <= *at || e.at != start.at || e.index != start.index + offset {
                    return None;
                }
                resolve(&self.index, f, e)?;
            }
        }
        let calls = first
            .calls
            .iter()
            .map(|e| format!("{}:{}", e.target, self.line(e.at)))
            .collect::<Vec<_>>()
            .join(", ");
        if !unpacked {
            return Some(format!(
                "{} travel unchanged from the signature to {calls}. Check whether these parameters represent one concept before grouping them. Preserve public callers and test both helpers.",
                names.join(", ")
            ));
        }
        Some(format!(
            "{} come from one call and travel together to {calls}. Consider an existing named result. Check positional order and test each consumer.",
            names.join(", ")
        ))
    }

    fn trace(
        &self,
        f: &Function,
        u: &Usage,
        route: String,
        depth: usize,
        leaves: &mut BTreeMap<String, BTreeSet<String>>,
    ) -> Option<()> {
        if depth > 12 || leaves.len() >= 32 {
            return None;
        }
        if u.fields.len() == u.reads {
            // Indistinguishable same-line routes must not overwrite a leaf or evade the cap.
            return leaves
                .insert(route, u.fields.iter().map(|s| s.to_string()).collect())
                .is_none()
                .then_some(());
        }
        if u.calls.len() != u.reads {
            return None;
        }
        for &edge in &u.calls {
            let (next, usage) = resolve(&self.index, f, edge)?;
            self.trace(
                next,
                usage,
                format!("{route} -> {}:{}", edge.target, self.line(edge.at)),
                depth + 1,
                leaves,
            )?;
        }
        Some(())
    }

    fn split(
        &self,
        owner: &str,
        f: &Function,
        n: &str,
        u: &Usage,
        conflicts: bool,
    ) -> Option<String> {
        if u.calls.len() < 2 || u.writes > usize::from(!f.params.contains(&n)) {
            return None;
        }
        // Two projections of a domain object often belong together. Look
        // for wider fan-out, forwarding, or an otherwise viable KT101.
        let mut targets = BTreeSet::new();
        let mut forwarded = false;
        for &edge in &u.calls {
            let (_, usage) = resolve(&self.index, f, edge)?;
            targets.insert(edge.target);
            forwarded |= !usage.calls.is_empty();
        }
        if targets.len() < 2 || (!conflicts && !forwarded && targets.len() < 3) {
            return None;
        }
        let mut leaves = BTreeMap::new();
        self.trace(f, u, format!("{owner}({n})"), 0, &mut leaves)?;
        if leaves.len() < 2 {
            return None;
        }
        let mut seen = BTreeSet::new();
        let mut routes = vec![];
        for (route, fields) in leaves {
            if fields.iter().any(|s| !seen.insert(s.clone())) {
                return None;
            }
            routes.push(format!(
                "{route} reads {}",
                fields.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        Some(format!(
            "{}. Pass each consumer only its fields, keeping related values together. Check access timing and test each path.",
            routes.join(". ")
        ))
    }
}

pub type Boundary<'a> = (usize, BTreeSet<(&'a str, usize)>);

fn boundary<'a>(u: &Usage<'a>, width: usize) -> Boundary<'a> {
    (width, u.calls.iter().map(|e| (e.target, e.index)).collect())
}

pub fn review<'a>(
    body: &'a [Stmt],
    source: &str,
    mut emit: impl FnMut(usize, &'static str, String, Boundary<'a>),
) {
    let mut index = Index::new();
    let mut seen = BTreeSet::new();
    for stmt in body {
        let Stmt::FunctionDef(def) = stmt else {
            continue;
        };
        let key = def.name.as_str();
        if !seen.insert(key) {
            index.remove(key);
            continue;
        }
        let p = &def.parameters;
        if !def.decorator_list.is_empty()
            || p.vararg.is_some()
            || p.kwarg.is_some()
            || !p.kwonlyargs.is_empty()
        {
            continue;
        }
        let mut f = Function {
            params: p
                .iter_non_variadic_params()
                .map(|x| x.parameter.name.as_str())
                .collect(),
            ..Function::default()
        };
        for s in &def.body {
            f.visit_stmt(s);
        }
        if !f.ambiguous {
            f.parameter_groups(def.start());
            index.insert(key, f);
        }
    }
    let evidence = Evidence {
        lines: source.match_indices('\n').map(|(i, _)| i).collect(),
        index,
    };
    for (owner, f) in &evidence.index {
        // A narrower input takes priority over bundling values through the same calls.
        let groups: Vec<_> = f
            .groups
            .iter()
            .filter_map(|g| evidence.group(f, g).map(|msg| (g, msg)))
            .collect();
        let grouped: BTreeSet<_> = groups
            .iter()
            .flat_map(|(g, _)| g.names.iter().copied())
            .collect();
        let mut claimed = BTreeSet::new();
        for (n, u) in &f.usage {
            if !f.params.contains(n) && u.writes != 1 {
                continue;
            }
            if let Some(message) = evidence.split(owner, f, n, u, grouped.contains(n))
                && u.calls.iter().all(|e| !claimed.contains(&e.at))
            {
                claimed.extend(u.calls.iter().map(|e| e.at));
                emit(
                    evidence.line(u.calls[0].at),
                    "KT102",
                    message,
                    boundary(u, 1),
                );
            }
        }
        for (group, message) in groups {
            let u = &f.usage[group.names[0]];
            if u.calls.iter().all(|e| !claimed.contains(&e.at)) {
                claimed.extend(u.calls.iter().map(|e| e.at));
                emit(
                    evidence.line(group.at),
                    "KT101",
                    message,
                    boundary(u, group.names.len()),
                );
            }
        }
    }
}
