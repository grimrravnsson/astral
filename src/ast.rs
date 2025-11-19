// ast.rs - Abstract Syntax Tree pour A.S.T.R.A.L

use crate::lexer::{Token, TokenType, Span};

/// Programme complet
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub attributes: Vec<ProgramAttribute>,
    pub items: Vec<Item>,
}

/// Attributs de programme (#![...])
#[derive(Debug, Clone, PartialEq)]
pub enum ProgramAttribute {
    NoStd,
    NoMain,
    Kernel,
}

/// Items de niveau supérieur
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Function(Function),
    Struct(Struct),
    Trait(Trait),
    Implementation(Implementation),
    TypeAlias(TypeAlias),
    Constant(Constant),
    Use(UseDeclaration),
}

/// Déclaration d'utilisation
#[derive(Debug, Clone, PartialEq)]
pub struct UseDeclaration {
    pub path: Vec<String>,
    pub is_wildcard: bool,
    pub span: Span,
}

/// Fonction
#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub attributes: Vec<Attribute>,
    pub name: String,
    pub generic_params: Vec<GenericParam>,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<Type>,
    pub body: Block,
    pub span: Span,
}

/// Paramètre générique
#[derive(Debug, Clone, PartialEq)]
pub enum GenericParam {
    Type {
        name: String,
        bound: Option<String>,
    },
    Const {
        name: String,
        type_: Type,
    },
}

/// Paramètre de fonction
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub type_: Type,
    pub is_mut: bool,
    pub is_ref: bool,
    pub span: Span,
}

/// Attribut
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub args: Vec<AttributeArg>,
    pub span: Span,
}

/// Argument d'attribut
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeArg {
    String(String),
    Integer(String),
    Identifier(String),
}

/// Structure
#[derive(Debug, Clone, PartialEq)]
pub struct Struct {
    pub attributes: Vec<Attribute>,
    pub name: String,
    pub generic_params: Vec<GenericParam>,
    pub fields: Vec<StructField>,
    pub span: Span,
}

/// Champ de structure
#[derive(Debug, Clone, PartialEq)]
pub struct StructField {
    pub attributes: Vec<Attribute>,
    pub name: String,
    pub type_: Type,
    pub span: Span,
}

/// Trait
#[derive(Debug, Clone, PartialEq)]
pub struct Trait {
    pub name: String,
    pub items: Vec<TraitItem>,
    pub span: Span,
}

/// Item de trait
#[derive(Debug, Clone, PartialEq)]
pub enum TraitItem {
    Function {
        name: String,
        parameters: Vec<Parameter>,
        return_type: Option<Type>,
        span: Span,
    },
}

/// Implémentation
#[derive(Debug, Clone, PartialEq)]
pub struct Implementation {
    pub trait_name: String,
    pub type_: Type,
    pub items: Vec<Function>,
    pub span: Span,
}

/// Alias de type
#[derive(Debug, Clone, PartialEq)]
pub struct TypeAlias {
    pub name: String,
    pub type_: Type,
    pub span: Span,
}

/// Constante
#[derive(Debug, Clone, PartialEq)]
pub struct Constant {
    pub name: String,
    pub type_: Type,
    pub value: Expression,
    pub span: Span,
}

/// Types
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Primitive(PrimitiveType, Span),
    Unit(UnitType, Span),
    Array {
        element_type: Box<Type>,
        size: ArraySize,
        span: Span,
    },
    Slice {
        element_type: Box<Type>,
        span: Span,
    },
    Reference {
        is_mut: bool,
        inner: Box<Type>,
        span: Span,
    },
    Pointer {
        is_mut: bool,
        inner: Box<Type>,
        span: Span,
    },
    Generic {
        name: String,
        args: Vec<GenericArg>,
        span: Span,
    },
    Precise {
        bits: String,
        span: Span,
    },
    Qualified {
        type_: Box<Type>,
        address: String,
        span: Span,
    },
    Never(Span),
    Void(Span),
    Function {
        params: Vec<Type>,
        return_type: Box<Type>,
        span: Span,
    },
}

/// Types primitifs
#[derive(Debug, Clone, PartialEq)]
pub enum PrimitiveType {
    U8, U16, U32, U64, U128, USize,
    I8, I16, I32, I64, I128, ISize,
    F32, F64,
    Str,
    Bool,
}

/// Types d'unités scientifiques
#[derive(Debug, Clone, PartialEq)]
pub enum UnitType {
    Simple(SimpleUnit),
    Composite(Box<UnitType>, UnitOp, Box<UnitType>),
    Power(Box<UnitType>, u32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum SimpleUnit {
    Meter,
    Second,
    Kilogram,
    Newton,
    Joule,
    Pascal,
    Hertz,
    Ampere,
    Kelvin,
    Mole,
    Candela,
    Hamiltonian,
    Complex,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnitOp {
    Multiply,
    Divide,
}

/// Taille de tableau
#[derive(Debug, Clone, PartialEq)]
pub enum ArraySize {
    Literal(String),
    Const(String),
}

/// Argument générique
#[derive(Debug, Clone, PartialEq)]
pub enum GenericArg {
    Type(Type),
    Const(String),
}

/// Bloc d'instructions
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub span: Span,
}

/// Instructions
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Let {
        attributes: Vec<Attribute>,
        name: String,
        type_: Option<Type>,
        value: Option<Expression>,
        is_mut: bool,
        span: Span,
    },
    Expression {
        expr: Expression,
        span: Span,
    },
    Return {
        value: Option<Expression>,
        span: Span,
    },
    If {
        condition: Expression,
        then_block: Block,
        else_block: Option<Block>,
        span: Span,
    },
    For {
        variable: String,
        range: Expression,
        body: Block,
        span: Span,
    },
    ParallelFor {
        variable: String,
        range: Expression,
        body: Block,
        span: Span,
    },
    Loop {
        body: Block,
        span: Span,
    },
    Match {
        expr: Expression,
        arms: Vec<MatchArm>,
        span: Span,
    },
    Unsafe {
        block: Block,
        span: Span,
    },
    Asm {
        instructions: Vec<String>,
        span: Span,
    },
}

/// Bras de match
#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: MatchBody,
    pub span: Span,
}

/// Pattern de match
#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Ok(String),
    Err(Vec<String>), // path qualifié
}

/// Corps de match
#[derive(Debug, Clone, PartialEq)]
pub enum MatchBody {
    Expression(Expression),
    FunctionCall(String, Vec<Expression>),
}

/// Expressions
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal {
        value: Literal,
        span: Span,
    },
    Identifier {
        name: String,
        span: Span,
    },
    Path {
        segments: Vec<String>,
        span: Span,
    },
    Binary {
        left: Box<Expression>,
        op: BinaryOp,
        right: Box<Expression>,
        span: Span,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expression>,
        span: Span,
    },
    Assignment {
        target: Box<Expression>,
        op: AssignOp,
        value: Box<Expression>,
        span: Span,
    },
    FunctionCall {
        name: String,
        args: Vec<Expression>,
        span: Span,
    },
    MethodCall {
        object: Box<Expression>,
        method: String,
        args: Vec<Expression>,
        span: Span,
    },
    FieldAccess {
        object: Box<Expression>,
        field: String,
        span: Span,
    },
    Index {
        array: Box<Expression>,
        index: Box<Expression>,
        span: Span,
    },
    Array {
        elements: Vec<Expression>,
        span: Span,
    },
    Range {
        start: Box<Expression>,
        end: Box<Expression>,
        span: Span,
    },
    Cast {
        expr: Box<Expression>,
        type_: Type,
        span: Span,
    },
    Lambda {
        body: Block,
        span: Span,
    },
    Result {
        variant: ResultVariant,
        value: Box<Expression>,
        span: Span,
    },
}

/// Littéraux
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Integer(String),
    Float(String),
    String(String),
    Bool(bool),
}

/// Opérateurs binaires
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add, Sub, Mul, Div, Mod,
    Eq, Ne, Lt, Le, Gt, Ge,
    And, Or,
}

/// Opérateurs unaires
#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
    Deref,
    Ref,
    RefMut,
}

/// Opérateurs d'assignation
#[derive(Debug, Clone, PartialEq)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
}

/// Variantes de Result
#[derive(Debug, Clone, PartialEq)]
pub enum ResultVariant {
    Ok,
    Err,
}
