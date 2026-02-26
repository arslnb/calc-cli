use colored::Colorize;
use rustyline::DefaultEditor;

fn main() {
    println!(
        "{}",
        "calc-cli: full arithmetic calculator"
            .yellow()
            .bold()
    );
    println!(
        "{}",
        "Supports +, -, *, /, parentheses, and unary minus.".yellow()
    );
    println!(
        "{}",
        "Multiline: open parens or trailing operators continue on the next line."
            .yellow()
    );
    println!(
        "{}",
        "Examples: '3 + 5 * 2', '(1 + 2) * (3 - 1)', '-(-3 + 1)'"
            .yellow()
    );
    println!(
        "{}",
        "Type 'viz' to toggle equation visualization mode.".yellow()
    );
    println!(
        "{}",
        "Type 'graph <expr>' to plot f(x), e.g. 'graph x*x - 3*x + 2'"
            .yellow()
    );
    println!(
        "{}",
        "  Options: 'graph x*x -10 10' sets x range, 'graph x*x -10 10 60 20' sets size too."
            .yellow()
    );
    println!("{}\n", "Type 'quit' to exit.".yellow());

    let mut rl = DefaultEditor::new().expect("Failed to init line editor");
    let mut viz_mode = false;

    loop {
        let prompt = "> ".cyan().bold().to_string();
        let readline = rl.readline(&prompt);
        match readline {
            Ok(line) => {
                let input = line.trim().to_string();
                if input.is_empty() {
                    continue;
                }
                if input == "quit" || input == "exit" {
                    println!("Bye.");
                    break;
                }

                // Viz toggle commands
                match input.as_str() {
                    "viz" => {
                        viz_mode = !viz_mode;
                        if viz_mode {
                            println!(
                                "{}",
                                "Visualization mode ON".green().bold()
                            );
                        } else {
                            println!(
                                "{}",
                                "Visualization mode OFF".dimmed()
                            );
                        }
                        continue;
                    }
                    "viz on" => {
                        viz_mode = true;
                        println!(
                            "{}",
                            "Visualization mode ON".green().bold()
                        );
                        continue;
                    }
                    "viz off" => {
                        viz_mode = false;
                        println!(
                            "{}",
                            "Visualization mode OFF".dimmed()
                        );
                        continue;
                    }
                    _ => {}
                }

                // Graph command
                if input.starts_with("graph ") {
                    let rest = input[6..].trim();
                    let _ = rl.add_history_entry(&input);
                    match parse_graph_command(rest) {
                        Ok((expr_str, x_min, x_max, width, height)) => {
                            match parse_to_ast(&expr_str) {
                                Ok(ast) => {
                                    if !ast_contains_var(&ast) {
                                        eprintln!(
                                            "{}",
                                            "Error: expression has no variable 'x'. Use a regular evaluation instead."
                                                .red()
                                        );
                                        continue;
                                    }
                                    render_graph(&ast, x_min, x_max, width, height);
                                }
                                Err(e) => eprintln!("{}", format!("Error: {e}").red()),
                            }
                        }
                        Err(e) => eprintln!("{}", format!("Error: {e}").red()),
                    }
                    continue;
                }

                // Multiline accumulation
                let mut buffer = input;
                while is_incomplete(&buffer) {
                    let cont_prompt = ".. ".dimmed().to_string();
                    match rl.readline(&cont_prompt) {
                        Ok(cont_line) => {
                            let cont = cont_line.trim();
                            if cont.is_empty() {
                                // Blank continuation line cancels multiline
                                buffer.clear();
                                break;
                            }
                            buffer.push(' ');
                            buffer.push_str(cont);
                        }
                        Err(_) => {
                            buffer.clear();
                            break;
                        }
                    }
                }

                if buffer.is_empty() {
                    continue;
                }

                let _ = rl.add_history_entry(&buffer);

                if viz_mode {
                    match visualize(&buffer) {
                        Ok(()) => {}
                        Err(e) => eprintln!("{}", format!("Error: {e}").red()),
                    }
                } else {
                    match evaluate(&buffer) {
                        Ok(result) => {
                            if result == result.floor() && result.abs() < 1e15 {
                                println!(
                                    "{}",
                                    format!("= {}", result as i64).green().bold()
                                );
                            } else {
                                println!("{}", format!("= {result}").green().bold());
                            }
                        }
                        Err(e) => eprintln!("{}", format!("Error: {e}").red()),
                    }
                }
            }
            Err(
                rustyline::error::ReadlineError::Interrupted
                | rustyline::error::ReadlineError::Eof,
            ) => {
                println!("Bye.");
                break;
            }
            Err(e) => {
                eprintln!("{}", format!("Error: {e}").red());
                break;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Multiline detection
// ---------------------------------------------------------------------------

/// Returns true if the buffer looks like an incomplete expression:
/// - unmatched open parentheses
/// - trailing binary operator (+, -, *, /)
fn is_incomplete(input: &str) -> bool {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return false;
    }

    // Check unmatched parentheses
    let mut depth: i32 = 0;
    for ch in trimmed.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
    }
    if depth > 0 {
        return true;
    }

    // Check trailing operator
    let last = trimmed.chars().last().unwrap();
    matches!(last, '+' | '-' | '*' | '/')
}

// ---------------------------------------------------------------------------
// Public entry points
// ---------------------------------------------------------------------------

fn evaluate(expr: &str) -> Result<f64, String> {
    let tokens = tokenize(expr)?;
    let mut parser = Parser::new(tokens);
    let result = parser.parse_expr()?;
    if parser.pos < parser.tokens.len() {
        return Err(format!(
            "Unexpected token: {:?}",
            parser.tokens[parser.pos]
        ));
    }
    Ok(result)
}

fn parse_to_ast(expr: &str) -> Result<Expr, String> {
    let tokens = tokenize(expr)?;
    let mut parser = AstParser::new(tokens);
    let ast = parser.parse_expr()?;
    if parser.pos < parser.tokens.len() {
        return Err(format!(
            "Unexpected token: {:?}",
            parser.tokens[parser.pos]
        ));
    }
    Ok(ast)
}

// ---------------------------------------------------------------------------
// Visualization
// ---------------------------------------------------------------------------

fn visualize(expr: &str) -> Result<(), String> {
    let ast = parse_to_ast(expr)?;
    let result = eval_ast(&ast, None);

    // 1. Print the expression
    println!();
    println!("  {}", "Expression:".cyan().bold());
    println!("  {}", expr.white().bold());
    println!();

    // 2. Print the parse tree
    println!("  {}", "Parse Tree:".cyan().bold());
    let tree_lines = render_tree(&ast, "", true);
    for line in &tree_lines {
        println!("  {line}");
    }
    println!();

    // 3. Print step-by-step reduction
    println!("  {}", "Step-by-step:".cyan().bold());
    let steps = reduction_steps(&ast);
    for (i, step) in steps.iter().enumerate() {
        if i < steps.len() - 1 {
            println!("  {}  {}", format!("{}.", i + 1).dimmed(), step);
        } else {
            // Final result
            println!(
                "  {}  {}",
                format!("{}.", i + 1).dimmed(),
                step.green().bold()
            );
        }
    }
    println!();

    // 4. Print the result
    if result == result.floor() && result.abs() < 1e15 {
        println!(
            "{}",
            format!("= {}", result as i64).green().bold()
        );
    } else {
        println!("{}", format!("= {result}").green().bold());
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// AST
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Var(String),
    BinOp {
        op: Op,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Neg(Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl std::fmt::Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Op::Add => write!(f, "+"),
            Op::Sub => write!(f, "-"),
            Op::Mul => write!(f, "*"),
            Op::Div => write!(f, "/"),
        }
    }
}

/// Evaluate an AST. If vars is Some, substitute variable values.
/// If vars is None and a Var is encountered, returns 0.0 (should not happen
/// in normal evaluation path -- only graph path uses vars).
fn eval_ast(expr: &Expr, vars: Option<&std::collections::HashMap<String, f64>>) -> f64 {
    match expr {
        Expr::Num(n) => *n,
        Expr::Var(name) => {
            vars.and_then(|m| m.get(name)).copied().unwrap_or(0.0)
        }
        Expr::Neg(inner) => -eval_ast(inner, vars),
        Expr::BinOp { op, left, right } => {
            let l = eval_ast(left, vars);
            let r = eval_ast(right, vars);
            match op {
                Op::Add => l + r,
                Op::Sub => l - r,
                Op::Mul => l * r,
                Op::Div => l / r,
            }
        }
    }
}

/// Check if an AST contains any Var nodes.
fn ast_contains_var(expr: &Expr) -> bool {
    match expr {
        Expr::Num(_) => false,
        Expr::Var(_) => true,
        Expr::Neg(inner) => ast_contains_var(inner),
        Expr::BinOp { left, right, .. } => {
            ast_contains_var(left) || ast_contains_var(right)
        }
    }
}

fn format_num(n: f64) -> String {
    if n == n.floor() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

fn expr_to_string(expr: &Expr) -> String {
    match expr {
        Expr::Num(n) => format_num(*n),
        Expr::Var(name) => name.clone(),
        Expr::Neg(inner) => {
            let s = expr_to_string(inner);
            match inner.as_ref() {
                Expr::Num(_) | Expr::Var(_) => format!("-{s}"),
                _ => format!("-({s})"),
            }
        }
        Expr::BinOp { op, left, right } => {
            let ls = expr_to_string_with_parens(left, *op, true);
            let rs = expr_to_string_with_parens(right, *op, false);
            format!("{ls} {op} {rs}")
        }
    }
}

fn precedence(op: Op) -> u8 {
    match op {
        Op::Add | Op::Sub => 1,
        Op::Mul | Op::Div => 2,
    }
}

fn expr_to_string_with_parens(expr: &Expr, parent_op: Op, is_left: bool) -> String {
    match expr {
        Expr::BinOp { op, .. } => {
            let needs_parens = if is_left {
                precedence(*op) < precedence(parent_op)
            } else {
                precedence(*op) <= precedence(parent_op)
                    && !(precedence(*op) == precedence(parent_op)
                        && matches!(parent_op, Op::Add | Op::Mul))
            };
            if needs_parens {
                format!("({})", expr_to_string(expr))
            } else {
                expr_to_string(expr)
            }
        }
        _ => expr_to_string(expr),
    }
}

// ---------------------------------------------------------------------------
// Tree renderer (box-drawing)
// ---------------------------------------------------------------------------

fn render_tree(expr: &Expr, prefix: &str, is_last: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let connector = if prefix.is_empty() {
        ""
    } else if is_last {
        "└── "
    } else {
        "├── "
    };
    let child_prefix = if prefix.is_empty() {
        "".to_string()
    } else if is_last {
        format!("{prefix}    ")
    } else {
        format!("{prefix}│   ")
    };

    match expr {
        Expr::Num(n) => {
            lines.push(format!("{prefix}{connector}{}", format_num(*n).yellow()));
        }
        Expr::Var(name) => {
            lines.push(format!("{prefix}{connector}{}", name.green().bold()));
        }
        Expr::Neg(inner) => {
            lines.push(format!(
                "{prefix}{connector}{}",
                "neg".red().bold()
            ));
            lines.extend(render_tree(inner, &child_prefix, true));
        }
        Expr::BinOp { op, left, right } => {
            let op_str = match op {
                Op::Add => "+".to_string().cyan().bold().to_string(),
                Op::Sub => "-".to_string().cyan().bold().to_string(),
                Op::Mul => "*".to_string().magenta().bold().to_string(),
                Op::Div => "/".to_string().magenta().bold().to_string(),
            };
            lines.push(format!("{prefix}{connector}{op_str}"));
            lines.extend(render_tree(left, &child_prefix, false));
            lines.extend(render_tree(right, &child_prefix, true));
        }
    }

    lines
}

// ---------------------------------------------------------------------------
// Step-by-step reduction
// ---------------------------------------------------------------------------

/// Produces a sequence of expression strings showing each reduction step.
/// At each step, the deepest (highest-precedence, leftmost) reducible node
/// is evaluated and replaced with its numeric result.
fn reduction_steps(ast: &Expr) -> Vec<String> {
    let mut steps = Vec::new();
    let mut current = ast.clone();
    steps.push(expr_to_string(&current));

    loop {
        match reduce_one_step(&current) {
            Some(next) => {
                steps.push(expr_to_string(&next));
                current = next;
            }
            None => break,
        }
    }

    steps
}

/// Find the deepest, leftmost reducible operation and evaluate just that one.
/// Returns None if the expression is already a Num.
fn reduce_one_step(expr: &Expr) -> Option<Expr> {
    match expr {
        Expr::Num(_) | Expr::Var(_) => None,
        Expr::Neg(inner) => {
            // Try reducing inside first
            if let Some(reduced) = reduce_one_step(inner) {
                Some(Expr::Neg(Box::new(reduced)))
            } else {
                // inner is a Num, so evaluate the negation
                Some(Expr::Num(-eval_ast(inner, None)))
            }
        }
        Expr::BinOp { op, left, right } => {
            // Try reducing left subtree first
            if let Some(reduced) = reduce_one_step(left) {
                return Some(Expr::BinOp {
                    op: *op,
                    left: Box::new(reduced),
                    right: right.clone(),
                });
            }
            // Then right subtree
            if let Some(reduced) = reduce_one_step(right) {
                return Some(Expr::BinOp {
                    op: *op,
                    left: left.clone(),
                    right: Box::new(reduced),
                });
            }
            // Both sides are Num, evaluate this node
            Some(Expr::Num(eval_ast(expr, None)))
        }
    }
}

// ---------------------------------------------------------------------------
// Tokens
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Var(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            ' ' | '\t' => {
                chars.next();
            }
            '+' => {
                tokens.push(Token::Plus);
                chars.next();
            }
            '-' => {
                tokens.push(Token::Minus);
                chars.next();
            }
            '*' => {
                tokens.push(Token::Star);
                chars.next();
            }
            '/' => {
                tokens.push(Token::Slash);
                chars.next();
            }
            '(' => {
                tokens.push(Token::LParen);
                chars.next();
            }
            ')' => {
                tokens.push(Token::RParen);
                chars.next();
            }
            c if c.is_ascii_digit() || c == '.' => {
                let mut num_str = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() || c == '.' {
                        num_str.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let value: f64 = num_str
                    .parse()
                    .map_err(|_| format!("Invalid number: '{num_str}'"))?;
                tokens.push(Token::Num(value));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut ident = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        ident.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Var(ident));
            }
            other => return Err(format!("Unexpected character: '{other}'")),
        }
    }

    Ok(tokens)
}

// ---------------------------------------------------------------------------
// Recursive descent parser (evaluating, original)
//
// Grammar (standard arithmetic precedence):
//   expr   -> term (('+' | '-') term)*
//   term   -> unary (('*' | '/') unary)*
//   unary  -> '-' unary | primary
//   primary -> NUMBER | VAR | '(' expr ')'
// ---------------------------------------------------------------------------

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let tok = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    fn expect(&mut self, expected: &Token) -> Result<(), String> {
        match self.advance() {
            Some(ref tok) if tok == expected => Ok(()),
            Some(tok) => Err(format!("Expected {expected:?}, got {tok:?}")),
            None => Err(format!("Expected {expected:?}, got end of input")),
        }
    }

    // expr -> term (('+' | '-') term)*
    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut left = self.parse_term()?;

        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.advance();
                    left += self.parse_term()?;
                }
                Token::Minus => {
                    self.advance();
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    // term -> unary (('*' | '/') unary)*
    fn parse_term(&mut self) -> Result<f64, String> {
        let mut left = self.parse_unary()?;

        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.advance();
                    left *= self.parse_unary()?;
                }
                Token::Slash => {
                    self.advance();
                    let right = self.parse_unary()?;
                    if right == 0.0 {
                        return Err("Division by zero".to_string());
                    }
                    left /= right;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    // unary -> '-' unary | '+' unary | primary
    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(Token::Minus) => {
                self.advance();
                Ok(-self.parse_unary()?)
            }
            Some(Token::Plus) => {
                self.advance();
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }

    // primary -> NUMBER | '(' expr ')'
    fn parse_primary(&mut self) -> Result<f64, String> {
        match self.advance() {
            Some(Token::Num(n)) => Ok(n),
            Some(Token::Var(name)) => {
                Err(format!("Cannot evaluate variable '{name}' in numeric mode. Use 'graph' command for expressions with variables."))
            }
            Some(Token::LParen) => {
                let val = self.parse_expr()?;
                self.expect(&Token::RParen)?;
                Ok(val)
            }
            Some(tok) => Err(format!("Unexpected token: {tok:?}")),
            None => Err("Unexpected end of expression".to_string()),
        }
    }
}

// ---------------------------------------------------------------------------
// AST-building parser
// ---------------------------------------------------------------------------

struct AstParser {
    tokens: Vec<Token>,
    pos: usize,
}

impl AstParser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let tok = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    fn expect(&mut self, expected: &Token) -> Result<(), String> {
        match self.advance() {
            Some(ref tok) if tok == expected => Ok(()),
            Some(tok) => Err(format!("Expected {expected:?}, got {tok:?}")),
            None => Err(format!("Expected {expected:?}, got end of input")),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;

        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = Expr::BinOp {
                        op: Op::Add,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                Token::Minus => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = Expr::BinOp {
                        op: Op::Sub,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;

        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.advance();
                    let right = self.parse_unary()?;
                    left = Expr::BinOp {
                        op: Op::Mul,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                Token::Slash => {
                    self.advance();
                    let right = self.parse_unary()?;
                    left = Expr::BinOp {
                        op: Op::Div,
                        left: Box::new(left),
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Token::Minus) => {
                self.advance();
                let inner = self.parse_unary()?;
                Ok(Expr::Neg(Box::new(inner)))
            }
            Some(Token::Plus) => {
                self.advance();
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.advance() {
            Some(Token::Num(n)) => Ok(Expr::Num(n)),
            Some(Token::Var(name)) => Ok(Expr::Var(name)),
            Some(Token::LParen) => {
                let expr = self.parse_expr()?;
                self.expect(&Token::RParen)?;
                Ok(expr)
            }
            Some(tok) => Err(format!("Unexpected token: {tok:?}")),
            None => Err("Unexpected end of expression".to_string()),
        }
    }
}

// ---------------------------------------------------------------------------
// Graph command parsing
// ---------------------------------------------------------------------------

/// Parse a graph command string. Supported forms:
///   graph <expr>                       -- defaults: x in [-10, 10], 60x20
///   graph <expr> <xmin> <xmax>         -- custom range, default size
///   graph <expr> <xmin> <xmax> <w> <h> -- custom range and size
///
/// The tricky part: the expression itself can contain negative numbers that
/// look like range args. We handle this by parsing from the end: if the last
/// N tokens are valid numbers we peel them off as config.
fn parse_graph_command(input: &str) -> Result<(String, f64, f64, usize, usize), String> {
    // Default values
    let default_x_min = -10.0_f64;
    let default_x_max = 10.0_f64;
    let default_width = 70_usize;
    let default_height = 25_usize;

    // Split into whitespace-separated tokens
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        return Err("No expression provided. Usage: graph <expr> [xmin xmax] [width height]".into());
    }

    // Try to detect trailing numeric args.
    // Strategy: try 4 trailing nums (xmin xmax w h), then 2 (xmin xmax), then 0.
    // A "trailing num" must parse as f64 AND not be part of the expression
    // (heuristic: if the token before it is an operator or start of input, it's
    // part of the expression).

    // Helper: can this token be a standalone number (not a unary minus in expression)?
    let is_standalone_num = |idx: usize| -> bool {
        let s = parts[idx];
        if s.parse::<f64>().is_err() {
            return false;
        }
        // If it's negative, check if the previous token is an operator or open paren
        // (meaning this negative sign is unary, part of the expression)
        if s.starts_with('-') && idx > 0 {
            let prev = parts[idx - 1];
            let prev_last = prev.chars().last().unwrap_or(' ');
            // If previous ends with an operator or open paren, this is unary minus
            if matches!(prev_last, '+' | '-' | '*' | '/' | '(') {
                return false;
            }
        }
        true
    };

    // Try 4 trailing numbers
    if parts.len() >= 5 {
        let n = parts.len();
        if is_standalone_num(n - 1)
            && is_standalone_num(n - 2)
            && is_standalone_num(n - 3)
            && is_standalone_num(n - 4)
        {
            let h: usize = parts[n - 1]
                .parse::<f64>()
                .map(|v| v as usize)
                .map_err(|_| "Invalid height")?;
            let w: usize = parts[n - 2]
                .parse::<f64>()
                .map(|v| v as usize)
                .map_err(|_| "Invalid width")?;
            let x_max: f64 = parts[n - 3].parse().map_err(|_| "Invalid xmax")?;
            let x_min: f64 = parts[n - 4].parse().map_err(|_| "Invalid xmin")?;
            let expr_str = parts[..n - 4].join(" ");
            if expr_str.is_empty() {
                return Err("No expression provided.".into());
            }
            return Ok((expr_str, x_min, x_max, w.max(20), h.max(5)));
        }
    }

    // Try 2 trailing numbers
    if parts.len() >= 3 {
        let n = parts.len();
        if is_standalone_num(n - 1) && is_standalone_num(n - 2) {
            let x_max: f64 = parts[n - 1].parse().map_err(|_| "Invalid xmax")?;
            let x_min: f64 = parts[n - 2].parse().map_err(|_| "Invalid xmin")?;
            let expr_str = parts[..n - 2].join(" ");
            if expr_str.is_empty() {
                return Err("No expression provided.".into());
            }
            return Ok((expr_str, x_min, x_max, default_width, default_height));
        }
    }

    // No trailing numbers -- entire input is the expression
    Ok((input.to_string(), default_x_min, default_x_max, default_width, default_height))
}

// ---------------------------------------------------------------------------
// Graph renderer
// ---------------------------------------------------------------------------

/// Evaluate the AST as f(x) at a given x value.
fn eval_at(ast: &Expr, x: f64) -> f64 {
    let mut vars = std::collections::HashMap::new();
    vars.insert("x".to_string(), x);
    eval_ast(ast, Some(&vars))
}

/// Sample the function across the x range and return (x_values, y_values).
fn sample_function(ast: &Expr, x_min: f64, x_max: f64, n_samples: usize) -> (Vec<f64>, Vec<f64>) {
    let mut xs = Vec::with_capacity(n_samples);
    let mut ys = Vec::with_capacity(n_samples);
    let step = (x_max - x_min) / (n_samples as f64 - 1.0).max(1.0);
    for i in 0..n_samples {
        let x = x_min + step * i as f64;
        let y = eval_at(ast, x);
        xs.push(x);
        ys.push(y);
    }
    (xs, ys)
}

/// Render an ASCII graph of f(x).
fn render_graph(ast: &Expr, x_min: f64, x_max: f64, width: usize, height: usize) {
    // Sample at 2x width for smoother detection
    let n_samples = width * 2;
    let (xs, ys) = sample_function(ast, x_min, x_max, n_samples);

    // Filter out NaN/Inf for y-range calculation
    let valid_ys: Vec<f64> = ys.iter().copied().filter(|y| y.is_finite()).collect();
    if valid_ys.is_empty() {
        eprintln!("{}", "Error: function produces no finite values in the given range.".red());
        return;
    }

    let y_min_raw = valid_ys.iter().copied().fold(f64::INFINITY, f64::min);
    let y_max_raw = valid_ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    // Add a small margin (5%) so points don't sit on the edge
    let y_range = y_max_raw - y_min_raw;
    let margin = if y_range.abs() < 1e-12 { 1.0 } else { y_range * 0.05 };
    let y_min = y_min_raw - margin;
    let y_max = y_max_raw + margin;
    let y_span = y_max - y_min;

    // Build a grid: grid[row][col], row 0 = top (y_max)
    let mut grid = vec![vec![' '; width]; height];

    // Draw axis lines if zero is in range
    // Horizontal axis (y=0)
    if y_min <= 0.0 && y_max >= 0.0 {
        let row = ((y_max - 0.0) / y_span * (height as f64 - 1.0)).round() as usize;
        let row = row.min(height - 1);
        for col in 0..width {
            grid[row][col] = '\u{2500}'; // ─
        }
    }
    // Vertical axis (x=0)
    if x_min <= 0.0 && x_max >= 0.0 {
        let col = ((0.0 - x_min) / (x_max - x_min) * (width as f64 - 1.0)).round() as usize;
        let col = col.min(width - 1);
        for row in 0..height {
            if grid[row][col] == '\u{2500}' {
                grid[row][col] = '\u{253C}'; // ┼
            } else {
                grid[row][col] = '\u{2502}'; // │
            }
        }
    }

    // Plot the function using braille-inspired dots
    // Map each sample to a grid cell
    for i in 0..n_samples {
        let y = ys[i];
        if !y.is_finite() {
            continue;
        }
        let col_f = (xs[i] - x_min) / (x_max - x_min) * (width as f64 - 1.0);
        let row_f = (y_max - y) / y_span * (height as f64 - 1.0);
        let col = (col_f.round() as usize).min(width - 1);
        let row = (row_f.round() as usize).min(height - 1);

        // Use a filled dot character for the plot
        grid[row][col] = '\u{2588}'; // █
    }

    // Print header
    println!();
    let expr_str = expr_to_string(ast);
    println!(
        "  {} f(x) = {}",
        "Graph:".cyan().bold(),
        expr_str.white().bold()
    );
    println!(
        "  {} x: [{}, {}]  y: [{}, {}]",
        "Range:".dimmed(),
        format_axis_num(x_min),
        format_axis_num(x_max),
        format_axis_num(y_min_raw),
        format_axis_num(y_max_raw),
    );
    println!();

    // Y-axis label width
    let y_label_top = format_axis_num(y_max_raw);
    let y_label_mid = if y_min_raw <= 0.0 && y_max_raw >= 0.0 {
        "0".to_string()
    } else {
        format_axis_num((y_min_raw + y_max_raw) / 2.0)
    };
    let y_label_bot = format_axis_num(y_min_raw);
    let label_width = y_label_top
        .len()
        .max(y_label_mid.len())
        .max(y_label_bot.len())
        + 1;

    // Print the grid with y-axis labels
    for row in 0..height {
        // Y-axis label
        let label = if row == 0 {
            format!("{:>w$}", y_label_top, w = label_width)
        } else if row == height / 2 {
            format!("{:>w$}", y_label_mid, w = label_width)
        } else if row == height - 1 {
            format!("{:>w$}", y_label_bot, w = label_width)
        } else {
            format!("{:>w$}", "", w = label_width)
        };

        // Color the plot characters
        let colored_row: String = grid[row]
            .iter()
            .map(|&ch| {
                if ch == '\u{2588}' {
                    format!("{}", "\u{2588}".green().bold())
                } else if ch == '\u{2500}' || ch == '\u{2502}' || ch == '\u{253C}' {
                    format!("{}", ch.to_string().dimmed())
                } else {
                    " ".to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("");

        println!("  {} {}{}{}", label.dimmed(), "\u{2502}".dimmed(), colored_row, "\u{2502}".dimmed());
    }

    // X-axis bottom border
    let x_border: String = "\u{2500}".repeat(width);
    println!(
        "  {:>w$} {}",
        "",
        format!("\u{2514}{x_border}\u{2518}").dimmed(),
        w = label_width
    );

    // X-axis labels
    let x_label_left = format_axis_num(x_min);
    let x_label_right = format_axis_num(x_max);
    let x_label_mid = if x_min <= 0.0 && x_max >= 0.0 {
        "0".to_string()
    } else {
        format_axis_num((x_min + x_max) / 2.0)
    };
    let mid_pos = width / 2;
    // Place labels
    println!(
        "  {:>w$}  {:<left_w$}{:^mid_w$}{:>right_w$}",
        "",
        x_label_left.dimmed(),
        x_label_mid.dimmed(),
        x_label_right.dimmed(),
        w = label_width,
        left_w = mid_pos.saturating_sub(x_label_mid.len() / 2),
        mid_w = x_label_mid.len(),
        right_w = width.saturating_sub(mid_pos).saturating_sub(x_label_mid.len() / 2 + 1).max(1),
    );
    println!(
        "  {:>w$}  {:^axis_w$}",
        "",
        "x".dimmed(),
        w = label_width,
        axis_w = width,
    );
    println!();
}

fn format_axis_num(n: f64) -> String {
    if n == n.floor() && n.abs() < 1e9 {
        format!("{}", n as i64)
    } else {
        format!("{:.2}", n)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-10
    }

    // Basic operations
    #[test]
    fn addition() {
        assert!(approx_eq(evaluate("3 + 5").unwrap(), 8.0));
    }

    #[test]
    fn subtraction() {
        assert!(approx_eq(evaluate("10 - 4").unwrap(), 6.0));
    }

    #[test]
    fn multiplication() {
        assert!(approx_eq(evaluate("6 * 7").unwrap(), 42.0));
    }

    #[test]
    fn division() {
        assert!(approx_eq(evaluate("15 / 4").unwrap(), 3.75));
    }

    // Operator precedence
    #[test]
    fn precedence_mul_over_add() {
        assert!(approx_eq(evaluate("3 + 5 * 2").unwrap(), 13.0));
    }

    #[test]
    fn precedence_div_over_sub() {
        assert!(approx_eq(evaluate("10 - 6 / 2").unwrap(), 7.0));
    }

    #[test]
    fn mixed_precedence() {
        assert!(approx_eq(evaluate("2 + 3 * 4 - 6 / 2").unwrap(), 11.0));
    }

    // Parentheses
    #[test]
    fn simple_parens() {
        assert!(approx_eq(evaluate("(3 + 5) * 2").unwrap(), 16.0));
    }

    #[test]
    fn nested_parens() {
        assert!(approx_eq(
            evaluate("((2 + 3) * (4 - 1))").unwrap(),
            15.0
        ));
    }

    #[test]
    fn deeply_nested() {
        assert!(approx_eq(
            evaluate("(((1 + 2) * 3) - (4 / (1 + 1)))").unwrap(),
            7.0
        ));
    }

    #[test]
    fn complex_expression() {
        assert!(approx_eq(
            evaluate("(10 + 5) * 2 / (3 + 2) - 1").unwrap(),
            5.0
        ));
    }

    // Unary minus
    #[test]
    fn unary_minus() {
        assert!(approx_eq(evaluate("-5").unwrap(), -5.0));
    }

    #[test]
    fn unary_minus_in_parens() {
        assert!(approx_eq(evaluate("-(-3 + 1)").unwrap(), 2.0));
    }

    #[test]
    fn double_negative() {
        assert!(approx_eq(evaluate("--5").unwrap(), 5.0));
    }

    #[test]
    fn unary_with_mul() {
        assert!(approx_eq(evaluate("-3 * -2").unwrap(), 6.0));
    }

    // Decimals
    #[test]
    fn decimals() {
        assert!(approx_eq(evaluate("1.5 * 2.0 + 0.5").unwrap(), 3.5));
    }

    // Edge cases
    #[test]
    fn single_number() {
        assert!(approx_eq(evaluate("42").unwrap(), 42.0));
    }

    #[test]
    fn division_by_zero() {
        assert!(evaluate("1 / 0").is_err());
    }

    #[test]
    fn mismatched_parens() {
        assert!(evaluate("(3 + 5").is_err());
    }

    #[test]
    fn empty_input() {
        assert!(evaluate("").is_err());
    }

    #[test]
    fn chained_operations() {
        assert!(approx_eq(evaluate("1 + 2 + 3 - 1").unwrap(), 5.0));
    }

    // Stress: long expression
    #[test]
    fn long_expression() {
        assert!(approx_eq(evaluate("1 * 2 * 3 * 4 * 5").unwrap(), 120.0));
    }

    // ----- Multiline detection tests -----

    #[test]
    fn incomplete_open_paren() {
        assert!(is_incomplete("(3 + 5"));
        assert!(is_incomplete("((2 + 3)"));
    }

    #[test]
    fn incomplete_trailing_operator() {
        assert!(is_incomplete("3 +"));
        assert!(is_incomplete("10 -"));
        assert!(is_incomplete("5 *"));
        assert!(is_incomplete("8 /"));
    }

    #[test]
    fn complete_expression() {
        assert!(!is_incomplete("3 + 5"));
        assert!(!is_incomplete("(3 + 5)"));
        assert!(!is_incomplete("(3 + 5) * 2"));
        assert!(!is_incomplete("42"));
    }

    #[test]
    fn complete_balanced_parens() {
        assert!(!is_incomplete("((2 + 3) * (4 - 1))"));
    }

    #[test]
    fn empty_not_incomplete() {
        assert!(!is_incomplete(""));
        assert!(!is_incomplete("   "));
    }

    #[test]
    fn multiline_concat_evaluates() {
        // Simulate what happens when lines are concatenated
        let line1 = "(10 + 5)";
        let line2 = "* 2";
        let line3 = "/ (3 + 2)";
        let line4 = "- 1";
        let combined = format!("{line1} {line2} {line3} {line4}");
        assert!(approx_eq(evaluate(&combined).unwrap(), 5.0));
    }

    #[test]
    fn multiline_trailing_plus() {
        let line1 = "1 +";
        let line2 = "2 +";
        let line3 = "3";
        assert!(is_incomplete(line1));
        let buf = format!("{line1} {line2}");
        assert!(is_incomplete(&buf));
        let full = format!("{buf} {line3}");
        assert!(!is_incomplete(&full));
        assert!(approx_eq(evaluate(&full).unwrap(), 6.0));
    }

    // ----- AST / Visualization tests -----

    #[test]
    fn ast_simple_addition() {
        let ast = parse_to_ast("3 + 5").unwrap();
        assert_eq!(
            ast,
            Expr::BinOp {
                op: Op::Add,
                left: Box::new(Expr::Num(3.0)),
                right: Box::new(Expr::Num(5.0)),
            }
        );
    }

    #[test]
    fn ast_precedence() {
        // 3 + 5 * 2 should parse as 3 + (5 * 2)
        let ast = parse_to_ast("3 + 5 * 2").unwrap();
        assert_eq!(
            ast,
            Expr::BinOp {
                op: Op::Add,
                left: Box::new(Expr::Num(3.0)),
                right: Box::new(Expr::BinOp {
                    op: Op::Mul,
                    left: Box::new(Expr::Num(5.0)),
                    right: Box::new(Expr::Num(2.0)),
                }),
            }
        );
    }

    #[test]
    fn ast_unary_neg() {
        let ast = parse_to_ast("-5").unwrap();
        assert_eq!(ast, Expr::Neg(Box::new(Expr::Num(5.0))));
    }

    #[test]
    fn ast_nested_parens() {
        let ast = parse_to_ast("(3 + 5) * 2").unwrap();
        assert_eq!(
            ast,
            Expr::BinOp {
                op: Op::Mul,
                left: Box::new(Expr::BinOp {
                    op: Op::Add,
                    left: Box::new(Expr::Num(3.0)),
                    right: Box::new(Expr::Num(5.0)),
                }),
                right: Box::new(Expr::Num(2.0)),
            }
        );
    }

    #[test]
    fn eval_ast_matches_evaluate() {
        let cases = vec![
            "3 + 5",
            "3 + 5 * 2",
            "(3 + 5) * 2",
            "-5 + 3",
            "10 - 6 / 2",
            "(10 + 5) * 2 / (3 + 2) - 1",
        ];
        for expr in cases {
            let ast = parse_to_ast(expr).unwrap();
            let ast_result = eval_ast(&ast, None);
            let direct_result = evaluate(expr).unwrap();
            assert!(
                approx_eq(ast_result, direct_result),
                "Mismatch for '{expr}': ast={ast_result}, direct={direct_result}"
            );
        }
    }

    #[test]
    fn expr_to_string_roundtrip() {
        let ast = parse_to_ast("3 + 5 * 2").unwrap();
        let s = expr_to_string(&ast);
        // Should produce something like "3 + 5 * 2"
        assert!(approx_eq(evaluate(&s).unwrap(), 13.0));
    }

    #[test]
    fn reduction_steps_simple() {
        let ast = parse_to_ast("3 + 5").unwrap();
        let steps = reduction_steps(&ast);
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0], "3 + 5");
        assert_eq!(steps[1], "8");
    }

    #[test]
    fn reduction_steps_precedence() {
        // 3 + 5 * 2 -> 3 + 10 -> 13
        let ast = parse_to_ast("3 + 5 * 2").unwrap();
        let steps = reduction_steps(&ast);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0], "3 + 5 * 2");
        assert_eq!(steps[1], "3 + 10");
        assert_eq!(steps[2], "13");
    }

    #[test]
    fn reduction_steps_complex() {
        // (3 + 5) * 2 -> 8 * 2 -> 16
        let ast = parse_to_ast("(3 + 5) * 2").unwrap();
        let steps = reduction_steps(&ast);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0], "(3 + 5) * 2");
        assert_eq!(steps[1], "8 * 2");
        assert_eq!(steps[2], "16");
    }

    #[test]
    fn reduction_steps_negation() {
        let ast = parse_to_ast("-(-3 + 1)").unwrap();
        let steps = reduction_steps(&ast);
        // -(-3 + 1) -> -((-3) + 1) -> -(-3 + 1) -> -(-2) -> 2
        let last = steps.last().unwrap();
        assert_eq!(last, "2");
    }

    #[test]
    fn tree_render_not_empty() {
        let ast = parse_to_ast("3 + 5 * 2").unwrap();
        let lines = render_tree(&ast, "", true);
        assert!(!lines.is_empty());
    }

    // ----- Variable / Graph tests -----

    #[test]
    fn tokenize_variable() {
        let tokens = tokenize("x + 1").unwrap();
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0], Token::Var("x".to_string()));
        assert_eq!(tokens[1], Token::Plus);
        assert_eq!(tokens[2], Token::Num(1.0));
    }

    #[test]
    fn parse_variable_ast() {
        let ast = parse_to_ast("x * x + 1").unwrap();
        assert!(ast_contains_var(&ast));
    }

    #[test]
    fn eval_ast_with_var() {
        let ast = parse_to_ast("x * x - 3 * x + 2").unwrap();
        let mut vars = std::collections::HashMap::new();
        vars.insert("x".to_string(), 0.0);
        assert!(approx_eq(eval_ast(&ast, Some(&vars)), 2.0));
        vars.insert("x".to_string(), 1.0);
        assert!(approx_eq(eval_ast(&ast, Some(&vars)), 0.0));
        vars.insert("x".to_string(), 2.0);
        assert!(approx_eq(eval_ast(&ast, Some(&vars)), 0.0));
        vars.insert("x".to_string(), 3.0);
        assert!(approx_eq(eval_ast(&ast, Some(&vars)), 2.0));
    }

    #[test]
    fn eval_at_linear() {
        let ast = parse_to_ast("2 * x + 1").unwrap();
        assert!(approx_eq(eval_at(&ast, 0.0), 1.0));
        assert!(approx_eq(eval_at(&ast, 1.0), 3.0));
        assert!(approx_eq(eval_at(&ast, -1.0), -1.0));
        assert!(approx_eq(eval_at(&ast, 5.0), 11.0));
    }

    #[test]
    fn sample_function_length() {
        let ast = parse_to_ast("x").unwrap();
        let (xs, ys) = sample_function(&ast, -10.0, 10.0, 100);
        assert_eq!(xs.len(), 100);
        assert_eq!(ys.len(), 100);
        // Identity: y should equal x
        for i in 0..100 {
            assert!(approx_eq(xs[i], ys[i]));
        }
    }

    #[test]
    fn sample_function_quadratic() {
        let ast = parse_to_ast("x * x").unwrap();
        let (_xs, ys) = sample_function(&ast, -5.0, 5.0, 11);
        // At x=0, y=0; at x=5, y=25; at x=-5, y=25
        assert!(approx_eq(ys[5], 0.0)); // middle point x=0
        assert!(approx_eq(ys[0], 25.0)); // x=-5
        assert!(approx_eq(ys[10], 25.0)); // x=5
    }

    #[test]
    fn ast_no_var() {
        let ast = parse_to_ast("3 + 5").unwrap();
        assert!(!ast_contains_var(&ast));
    }

    #[test]
    fn ast_has_var() {
        let ast = parse_to_ast("x + 5").unwrap();
        assert!(ast_contains_var(&ast));
    }

    #[test]
    fn parse_graph_cmd_defaults() {
        let (expr, xmin, xmax, w, h) = parse_graph_command("x * x").unwrap();
        assert_eq!(expr, "x * x");
        assert!(approx_eq(xmin, -10.0));
        assert!(approx_eq(xmax, 10.0));
        assert_eq!(w, 70);
        assert_eq!(h, 25);
    }

    #[test]
    fn parse_graph_cmd_with_range() {
        let (expr, xmin, xmax, w, h) = parse_graph_command("x * x -5 5").unwrap();
        assert_eq!(expr, "x * x");
        assert!(approx_eq(xmin, -5.0));
        assert!(approx_eq(xmax, 5.0));
        assert_eq!(w, 70);
        assert_eq!(h, 25);
    }

    #[test]
    fn parse_graph_cmd_with_size() {
        let (expr, xmin, xmax, w, h) = parse_graph_command("x * x -5 5 80 30").unwrap();
        assert_eq!(expr, "x * x");
        assert!(approx_eq(xmin, -5.0));
        assert!(approx_eq(xmax, 5.0));
        assert_eq!(w, 80);
        assert_eq!(h, 30);
    }

    #[test]
    fn evaluate_rejects_variable() {
        assert!(evaluate("x + 1").is_err());
    }

    #[test]
    fn expr_to_string_with_var() {
        let ast = parse_to_ast("x * x + 1").unwrap();
        let s = expr_to_string(&ast);
        assert_eq!(s, "x * x + 1");
    }

    #[test]
    fn format_axis_num_integer() {
        assert_eq!(format_axis_num(5.0), "5");
        assert_eq!(format_axis_num(-10.0), "-10");
    }

    #[test]
    fn format_axis_num_decimal() {
        assert_eq!(format_axis_num(3.14), "3.14");
    }
}
