// semantic.rs - Analyseur Sémantique pour A.S.T.R.A.L

use crate::ast::*;
use std::collections::HashMap;
use std::fmt;

/// Erreur sémantique
#[derive(Debug, Clone)]
pub struct SemanticError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for SemanticError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Semantic error at line {}, column {}: {}",
            self.span.start.line, self.span.start.column, self.message
        )
    }
}

/// Contexte de type
#[derive(Debug, Clone, PartialEq)]
pub enum TypeContext {
    Primitive(PrimitiveType),
    Unit(String), // Type d'unité scientifique
    Struct(String),
    Array(Box<TypeContext>, usize),
    Reference(Box<TypeContext>, bool), // type, is_mut
    Pointer(Box<TypeContext>, bool),
    Function(Vec<TypeContext>, Box<TypeContext>),
    Generic(String),
    Void,
    Never,
    Unknown,
}

impl TypeContext {
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            TypeContext::Primitive(PrimitiveType::I8)
                | TypeContext::Primitive(PrimitiveType::I16)
                | TypeContext::Primitive(PrimitiveType::I32)
                | TypeContext::Primitive(PrimitiveType::I64)
                | TypeContext::Primitive(PrimitiveType::I128)
                | TypeContext::Primitive(PrimitiveType::ISize)
                | TypeContext::Primitive(PrimitiveType::U8)
                | TypeContext::Primitive(PrimitiveType::U16)
                | TypeContext::Primitive(PrimitiveType::U32)
                | TypeContext::Primitive(PrimitiveType::U64)
                | TypeContext::Primitive(PrimitiveType::U128)
                | TypeContext::Primitive(PrimitiveType::USize)
                | TypeContext::Primitive(PrimitiveType::F32)
                | TypeContext::Primitive(PrimitiveType::F64)
                | TypeContext::Unit(_)
        )
    }

    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            TypeContext::Primitive(PrimitiveType::I8)
                | TypeContext::Primitive(PrimitiveType::I16)
                | TypeContext::Primitive(PrimitiveType::I32)
                | TypeContext::Primitive(PrimitiveType::I64)
                | TypeContext::Primitive(PrimitiveType::I128)
                | TypeContext::Primitive(PrimitiveType::ISize)
                | TypeContext::Primitive(PrimitiveType::U8)
                | TypeContext::Primitive(PrimitiveType::U16)
                | TypeContext::Primitive(PrimitiveType::U32)
                | TypeContext::Primitive(PrimitiveType::U64)
                | TypeContext::Primitive(PrimitiveType::U128)
                | TypeContext::Primitive(PrimitiveType::USize)
        )
    }

    pub fn is_compatible_with(&self, other: &TypeContext) -> bool {
        if self == other {
            return true;
        }

        match (self, other) {
            // Promotions numériques
            (TypeContext::Primitive(a), TypeContext::Primitive(b)) => {
                Self::can_promote(a, b)
            }
            // Unités compatibles
            (TypeContext::Unit(_), TypeContext::Unit(_)) => true,
            _ => false,
        }
    }

    fn can_promote(from: &PrimitiveType, to: &PrimitiveType) -> bool {
        use PrimitiveType::*;
        matches!(
            (from, to),
            (I8, I16) | (I8, I32) | (I8, I64) | (I8, I128)
                | (I16, I32) | (I16, I64) | (I16, I128)
                | (I32, I64) | (I32, I128)
                | (I64, I128)
                | (U8, U16) | (U8, U32) | (U8, U64) | (U8, U128)
                | (U16, U32) | (U16, U64) | (U16, U128)
                | (U32, U64) | (U32, U128)
                | (U64, U128)
                | (F32, F64)
        )
    }
}

/// Symbole dans la table des symboles
#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub type_: TypeContext,
    pub is_mut: bool,
    pub is_initialized: bool,
}

/// Scope de symboles
#[derive(Debug, Clone)]
pub struct Scope {
    symbols: HashMap<String, Symbol>,
    parent: Option<Box<Scope>>,
}

impl Scope {
    pub fn new() -> Self {
        Scope {
            symbols: HashMap::new(),
            parent: None,
        }
    }

    pub fn with_parent(parent: Scope) -> Self {
        Scope {
            symbols: HashMap::new(),
            parent: Some(Box::new(parent)),
        }
    }

    pub fn insert(&mut self, name: String, symbol: Symbol) {
        self.symbols.insert(name, symbol);
    }

    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        if let Some(symbol) = self.symbols.get(name) {
            Some(symbol)
        } else if let Some(parent) = &self.parent {
            parent.lookup(name)
        } else {
            None
        }
    }

    pub fn lookup_mut(&mut self, name: &str) -> Option<&mut Symbol> {
        if self.symbols.contains_key(name) {
            self.symbols.get_mut(name)
        } else if let Some(parent) = &mut self.parent {
            parent.lookup_mut(name)
        } else {
            None
        }
    }
}

/// Analyseur sémantique
pub struct SemanticAnalyzer {
    scope: Scope,
    structs: HashMap<String, Vec<(String, TypeContext)>>,
    functions: HashMap<String, (Vec<TypeContext>, TypeContext)>,
    current_function_return_type: Option<TypeContext>,
    errors: Vec<SemanticError>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        SemanticAnalyzer {
            scope: Scope::new(),
            structs: HashMap::new(),
            functions: HashMap::new(),
            current_function_return_type: None,
            errors: Vec::new(),
        }
    }

    /// Analyser un programme complet
    pub fn analyze(&mut self, program: &Program) -> Result<(), Vec<SemanticError>> {
        // Première passe : collecter les structures et fonctions
        for item in &program.items {
            match item {
                Item::Struct(s) => self.register_struct(s)?,
                Item::Function(f) => self.register_function(f)?,
                Item::Constant(c) => self.register_constant(c)?,
                Item::TypeAlias(_) => {},
                Item::Trait(_) => {},
                Item::Implementation(_) => {},
                Item::Use(_) => {},
            }
        }

        // Deuxième passe : vérifier les fonctions
        for item in &program.items {
            if let Item::Function(f) = item {
                self.check_function(f)?;
            }
        }

        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors.clone())
        }
    }

    /// Enregistrer une structure
    fn register_struct(&mut self, struct_def: &Struct) -> Result<(), Vec<SemanticError>> {
        let mut fields = Vec::new();
        
        for field in &struct_def.fields {
            let field_type = self.resolve_type(&field.type_)?;
            fields.push((field.name.clone(), field_type));
        }

        self.structs.insert(struct_def.name.clone(), fields);
        Ok(())
    }

    /// Enregistrer une fonction
    fn register_function(&mut self, func: &Function) -> Result<(), Vec<SemanticError>> {
        let mut param_types = Vec::new();
        
        for param in &func.parameters {
            let param_type = self.resolve_type(&param.type_)?;
            param_types.push(param_type);
        }

        let return_type = if let Some(ret) = &func.return_type {
            self.resolve_type(ret)?
        } else {
            TypeContext::Void
        };

        self.functions.insert(func.name.clone(), (param_types, return_type));
        Ok(())
    }

    /// Enregistrer une constante
    fn register_constant(&mut self, constant: &Constant) -> Result<(), Vec<SemanticError>> {
        let const_type = self.resolve_type(&constant.type_)?;
        
        self.scope.insert(
            constant.name.clone(),
            Symbol {
                name: constant.name.clone(),
                type_: const_type,
                is_mut: false,
                is_initialized: true,
            },
        );

        Ok(())
    }

    /// Vérifier une fonction
    fn check_function(&mut self, func: &Function) -> Result<(), Vec<SemanticError>> {
        // Créer un nouveau scope pour la fonction
        let old_scope = std::mem::replace(&mut self.scope, Scope::new());
        self.scope.parent = Some(Box::new(old_scope));

        // Définir le type de retour actuel
        let return_type = if let Some(ret) = &func.return_type {
            self.resolve_type(ret)?
        } else {
            TypeContext::Void
        };
        self.current_function_return_type = Some(return_type);

        // Ajouter les paramètres au scope
        for param in &func.parameters {
            let param_type = self.resolve_type(&param.type_)?;
            self.scope.insert(
                param.name.clone(),
                Symbol {
                    name: param.name.clone(),
                    type_: param_type,
                    is_mut: param.is_mut,
                    is_initialized: true,
                },
            );
        }

        // Vérifier le corps de la fonction
        self.check_block(&func.body)?;

        // Restaurer le scope précédent
        if let Some(parent) = self.scope.parent.take() {
            self.scope = *parent;
        }

        self.current_function_return_type = None;

        Ok(())
    }

    /// Vérifier un bloc
    fn check_block(&mut self, block: &Block) -> Result<(), Vec<SemanticError>> {
        for statement in &block.statements {
            self.check_statement(statement)?;
        }
        Ok(())
    }

    /// Vérifier une instruction
    fn check_statement(&mut self, statement: &Statement) -> Result<(), Vec<SemanticError>> {
        match statement {
            Statement::Let { name, type_, value, is_mut, span, .. } => {
                let var_type = if let Some(t) = type_ {
                    self.resolve_type(t)?
                } else if let Some(val) = value {
                    self.infer_expression_type(val)?
                } else {
                    return Err(vec![SemanticError {
                        message: "Variable must have type annotation or initializer".to_string(),
                        span: *span,
                    }]);
                };

                // Vérifier l'initialisation si présente
                if let Some(val) = value {
                    let val_type = self.infer_expression_type(val)?;
                    if !var_type.is_compatible_with(&val_type) {
                        return Err(vec![SemanticError {
                            message: format!(
                                "Type mismatch: expected {:?}, found {:?}",
                                var_type, val_type
                            ),
                            span: *span,
                        }]);
                    }
                }

                self.scope.insert(
                    name.clone(),
                    Symbol {
                        name: name.clone(),
                        type_: var_type,
                        is_mut: *is_mut,
                        is_initialized: value.is_some(),
                    },
                );
            }

            Statement::Expression { expr, .. } => {
                self.infer_expression_type(expr)?;
            }

            Statement::Return { value, span } => {
                let return_type = if let Some(val) = value {
                    self.infer_expression_type(val)?
                } else {
                    TypeContext::Void
                };

                let expected_type = self.current_function_return_type.clone()
                    .unwrap_or(TypeContext::Void);

                if !expected_type.is_compatible_with(&return_type) {
                    return Err(vec![SemanticError {
                        message: format!(
                            "Return type mismatch: expected {:?}, found {:?}",
                            expected_type, return_type
                        ),
                        span: *span,
                    }]);
                }
            }

            Statement::If { condition, then_block, else_block, span } => {
                let cond_type = self.infer_expression_type(condition)?;
                if !matches!(cond_type, TypeContext::Primitive(PrimitiveType::Bool)) {
                    return Err(vec![SemanticError {
                        message: "If condition must be boolean".to_string(),
                        span: *span,
                    }]);
                }

                self.check_block(then_block)?;
                if let Some(else_blk) = else_block {
                    self.check_block(else_blk)?;
                }
            }

            Statement::For { variable, range, body, span } |
            Statement::ParallelFor { variable, range, body, span } => {
                let range_type = self.infer_expression_type(range)?;
                
                // Vérifier que c'est bien un range
                if !range_type.is_integer() {
                    return Err(vec![SemanticError {
                        message: "For loop range must be integer".to_string(),
                        span: *span,
                    }]);
                }

                // Créer un nouveau scope pour la boucle
                let old_scope = std::mem::replace(&mut self.scope, Scope::with_parent(self.scope.clone()));

                self.scope.insert(
                    variable.clone(),
                    Symbol {
                        name: variable.clone(),
                        type_: range_type,
                        is_mut: false,
                        is_initialized: true,
                    },
                );

                self.check_block(body)?;

                self.scope = old_scope;
            }

            Statement::Loop { body, .. } => {
                self.check_block(body)?;
            }

            Statement::Match { expr, arms, span } => {
                let expr_type = self.infer_expression_type(expr)?;

                for arm in arms {
                    match &arm.body {
                        MatchBody::Expression(e) => {
                            self.infer_expression_type(e)?;
                        }
                        MatchBody::FunctionCall(name, args) => {
                            if let Some((param_types, _)) = self.functions.get(name) {
                                if args.len() != param_types.len() {
                                    return Err(vec![SemanticError {
                                        message: format!(
                                            "Function {} expects {} arguments, got {}",
                                            name,
                                            param_types.len(),
                                            args.len()
                                        ),
                                        span: *span,
                                    }]);
                                }

                                for (arg, expected_type) in args.iter().zip(param_types.iter()) {
                                    let arg_type = self.infer_expression_type(arg)?;
                                    if !expected_type.is_compatible_with(&arg_type) {
                                        return Err(vec![SemanticError {
                                            message: format!(
                                                "Argument type mismatch: expected {:?}, found {:?}",
                                                expected_type, arg_type
                                            ),
                                            span: *span,
                                        }]);
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Statement::Unsafe { block, .. } => {
                self.check_block(block)?;
            }

            Statement::Asm { .. } => {
                // L'assembleur inline est toujours valide
            }
        }

        Ok(())
    }

    /// Inférer le type d'une expression
    fn infer_expression_type(&mut self, expr: &Expression) -> Result<TypeContext, Vec<SemanticError>> {
        match expr {
            Expression::Literal { value, .. } => {
                match value {
                    Literal::Integer(_) => Ok(TypeContext::Primitive(PrimitiveType::I32)),
                    Literal::Float(_) => Ok(TypeContext::Primitive(PrimitiveType::F64)),
                    Literal::String(_) => Ok(TypeContext::Primitive(PrimitiveType::Str)),
                    Literal::Bool(_) => Ok(TypeContext::Primitive(PrimitiveType::Bool)),
                }
            }

            Expression::Identifier { name, span } => {
                if let Some(symbol) = self.scope.lookup(name) {
                    if !symbol.is_initialized {
                        return Err(vec![SemanticError {
                            message: format!("Variable {} used before initialization", name),
                            span: *span,
                        }]);
                    }
                    Ok(symbol.type_.clone())
                } else {
                    Err(vec![SemanticError {
                        message: format!("Variable {} not found", name),
                        span: *span,
                    }])
                }
            }

            Expression::Binary { left, op, right, span } => {
                let left_type = self.infer_expression_type(left)?;
                let right_type = self.infer_expression_type(right)?;

                match op {
                    BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                        if !left_type.is_numeric() || !right_type.is_numeric() {
                            return Err(vec![SemanticError {
                                message: "Arithmetic operations require numeric types".to_string(),
                                span: *span,
                            }]);
                        }
                        Ok(left_type)
                    }
                    BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                        Ok(TypeContext::Primitive(PrimitiveType::Bool))
                    }
                    BinaryOp::And | BinaryOp::Or => {
                        if !matches!(left_type, TypeContext::Primitive(PrimitiveType::Bool))
                            || !matches!(right_type, TypeContext::Primitive(PrimitiveType::Bool))
                        {
                            return Err(vec![SemanticError {
                                message: "Logical operations require boolean types".to_string(),
                                span: *span,
                            }]);
                        }
                        Ok(TypeContext::Primitive(PrimitiveType::Bool))
                    }
                }
            }

            Expression::Unary { op, expr, span } => {
                let expr_type = self.infer_expression_type(expr)?;

                match op {
                    UnaryOp::Neg => {
                        if !expr_type.is_numeric() {
                            return Err(vec![SemanticError {
                                message: "Negation requires numeric type".to_string(),
                                span: *span,
                            }]);
                        }
                        Ok(expr_type)
                    }
                    UnaryOp::Not => {
                        if !matches!(expr_type, TypeContext::Primitive(PrimitiveType::Bool)) {
                            return Err(vec![SemanticError {
                                message: "Logical NOT requires boolean type".to_string(),
                                span: *span,
                            }]);
                        }
                        Ok(TypeContext::Primitive(PrimitiveType::Bool))
                    }
                    UnaryOp::Ref => Ok(TypeContext::Reference(Box::new(expr_type), false)),
                    UnaryOp::RefMut => Ok(TypeContext::Reference(Box::new(expr_type), true)),
                    UnaryOp::Deref => {
                        if let TypeContext::Reference(inner, _) | TypeContext::Pointer(inner, _) = expr_type {
                            Ok(*inner)
                        } else {
                            Err(vec![SemanticError {
                                message: "Dereference requires reference or pointer type".to_string(),
                                span: *span,
                            }])
                        }
                    }
                }
            }

            Expression::Assignment { target, value, span, .. } => {
                // Vérifier que la cible est mutable
                if let Expression::Identifier { name, .. } = target.as_ref() {
                    if let Some(symbol) = self.scope.lookup(name) {
                        if !symbol.is_mut {
                            return Err(vec![SemanticError {
                                message: format!("Cannot assign to immutable variable {}", name),
                                span: *span,
                            }]);
                        }
                    }
                }

                let target_type = self.infer_expression_type(target)?;
                let value_type = self.infer_expression_type(value)?;

                if !target_type.is_compatible_with(&value_type) {
                    return Err(vec![SemanticError {
                        message: format!(
                            "Type mismatch in assignment: expected {:?}, found {:?}",
                            target_type, value_type
                        ),
                        span: *span,
                    }]);
                }

                Ok(target_type)
            }

            Expression::FunctionCall { name, args, span } => {
                if let Some((param_types, return_type)) = self.functions.get(name) {
                    if args.len() != param_types.len() {
                        return Err(vec![SemanticError {
                            message: format!(
                                "Function {} expects {} arguments, got {}",
                                name,
                                param_types.len(),
                                args.len()
                            ),
                            span: *span,
                        }]);
                    }

                    for (arg, expected_type) in args.iter().zip(param_types.iter()) {
                        let arg_type = self.infer_expression_type(arg)?;
                        if !expected_type.is_compatible_with(&arg_type) {
                            return Err(vec![SemanticError {
                                message: format!(
                                    "Argument type mismatch: expected {:?}, found {:?}",
                                    expected_type, arg_type
                                ),
                                span: *span,
                            }]);
                        }
                    }

                    Ok(return_type.clone())
                } else {
                    Err(vec![SemanticError {
                        message: format!("Function {} not found", name),
                        span: *span,
                    }])
                }
            }

            Expression::MethodCall { object, method, args, span } => {
                let obj_type = self.infer_expression_type(object)?;
                
                // Chercher la méthode
                if let Some((param_types, return_type)) = self.functions.get(method) {
                    Ok(return_type.clone())
                } else {
                    Err(vec![SemanticError {
                        message: format!("Method {} not found", method),
                        span: *span,
                    }])
                }
            }

            Expression::FieldAccess { object, field, span } => {
                let obj_type = self.infer_expression_type(object)?;

                if let TypeContext::Struct(struct_name) = obj_type {
                    if let Some(fields) = self.structs.get(&struct_name) {
                        for (field_name, field_type) in fields {
                            if field_name == field {
                                return Ok(field_type.clone());
                            }
                        }
                    }
                }

                Err(vec![SemanticError {
                    message: format!("Field {} not found", field),
                    span: *span,
                }])
            }

            Expression::Index { array, index, span } => {
                let array_type = self.infer_expression_type(array)?;
                let index_type = self.infer_expression_type(index)?;

                if !index_type.is_integer() {
                    return Err(vec![SemanticError {
                        message: "Array index must be integer".to_string(),
                        span: *span,
                    }]);
                }

                if let TypeContext::Array(elem_type, _) = array_type {
                    Ok(*elem_type)
                } else {
                    Err(vec![SemanticError {
                        message: "Index operation requires array type".to_string(),
                        span: *span,
                    }])
                }
            }

            Expression::Array { elements, .. } => {
                if elements.is_empty() {
                    return Ok(TypeContext::Array(Box::new(TypeContext::Unknown), 0));
                }

                let elem_type = self.infer_expression_type(&elements[0])?;
                Ok(TypeContext::Array(Box::new(elem_type), elements.len()))
            }

            Expression::Range { start, end, .. } => {
                let start_type = self.infer_expression_type(start)?;
                let end_type = self.infer_expression_type(end)?;

                if !start_type.is_integer() || !end_type.is_integer() {
                    return Err(vec![SemanticError {
                        message: "Range bounds must be integers".to_string(),
                        span: expr.span(),
                    }]);
                }

                Ok(start_type)
            }

            Expression::Cast { expr, type_, .. } => {
                self.resolve_type(type_)
            }

            Expression::Lambda { .. } => {
                Ok(TypeContext::Unknown)
            }

            Expression::Result { .. } => {
                Ok(TypeContext::Generic("Result".to_string()))
            }

            Expression::Path { segments, span } => {
                // Chemins qualifiés - chercher la constante
                let name = segments.join("::");
                if let Some(symbol) = self.scope.lookup(&name) {
                    Ok(symbol.type_.clone())
                } else {
                    Err(vec![SemanticError {
                        message: format!("Path {} not found", name),
                        span: *span,
                    }])
                }
            }
        }
    }

    /// Résoudre un type AST en TypeContext
    fn resolve_type(&self, ast_type: &Type) -> Result<TypeContext, Vec<SemanticError>> {
        match ast_type {
            Type::Primitive(prim, _) => Ok(TypeContext::Primitive(prim.clone())),
            Type::Array { element_type, size, .. } => {
                let elem = self.resolve_type(element_type)?;
                let array_size = match size {
                    ArraySize::Literal(n) => n.parse::<usize>().unwrap_or(0),
                    ArraySize::Const(_) => 0,
                };
                Ok(TypeContext::Array(Box::new(elem), array_size))
            }
            Type::Reference { inner, is_mut, .. } => {
                let inner_type = self.resolve_type(inner)?;
                Ok(TypeContext::Reference(Box::new(inner_type), *is_mut))
            }
            Type::Pointer { inner, is_mut, .. } => {
                let inner_type = self.resolve_type(inner)?;
                Ok(TypeContext::Pointer(Box::new(inner_type), *is_mut))
            }
            Type::Generic { name, .. } => {
                if self.structs.contains_key(name) {
                    Ok(TypeContext::Struct(name.clone()))
                } else {
                    Ok(TypeContext::Generic(name.clone()))
                }
            }
            Type::Unit(unit, _) => Ok(TypeContext::Unit(format!("{:?}", unit))),
            Type::Void(_) => Ok(TypeContext::Void),
            Type::Never(_) => Ok(TypeContext::Never),
            _ => Ok(TypeContext::Unknown),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    #[test]
    fn test_type_checking() {
        let code = r#"
            fn add(a: i32, b: i32) -> i32 {
                return a + b;
            }
        "#;

        let mut lexer = Lexer::new(code);
        let tokens = lexer.tokenize().unwrap();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().unwrap();

        let mut analyzer = SemanticAnalyzer::new();
        assert!(analyzer.analyze(&program).is_ok());
    }

    #[test]
    fn test_type_mismatch() {
        let code = r#"
            fn test() -> i32 {
                return "string";
            }
        "#;

        let mut lexer = Lexer::new(code);
        let tokens = lexer.tokenize().unwrap();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().unwrap();

        let mut analyzer = SemanticAnalyzer::new();
        assert!(analyzer.analyze(&program).is_err());
    }
}
