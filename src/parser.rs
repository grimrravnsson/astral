// parser.rs - Parser pour A.S.T.R.A.L

use crate::ast::*;
use crate::lexer::{Token, TokenType, Span};
use std::fmt;

/// Erreur de parsing
#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Parse error at line {}, column {}: {}",
            self.span.start.line, self.span.start.column, self.message
        )
    }
}

/// Parser principal
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            current: 0,
        }
    }

    /// Parse un programme complet
    pub fn parse(&mut self) -> Result<Program, ParseError> {
        let mut attributes = Vec::new();
        let mut items = Vec::new();

        // Parser les attributs de programme
        while self.is_program_attribute() {
            attributes.push(self.parse_program_attribute()?);
        }

        // Parser les items
        while !self.is_at_end() {
            items.push(self.parse_item()?);
        }

        Ok(Program { attributes, items })
    }

    /// Parse un attribut de programme
    fn parse_program_attribute(&mut self) -> Result<ProgramAttribute, ParseError> {
        if let TokenType::ProgramAttr(attr) = &self.peek().token_type {
            let attr_str = attr.clone();
            self.advance();
            
            match attr_str.as_str() {
                "no_std" => Ok(ProgramAttribute::NoStd),
                "no_main" => Ok(ProgramAttribute::NoMain),
                "kernel" => Ok(ProgramAttribute::Kernel),
                _ => Err(ParseError {
                    message: format!("Unknown program attribute: {}", attr_str),
                    span: self.previous().span,
                }),
            }
        } else {
            Err(self.error("Expected program attribute"))
        }
    }

    /// Parse un item
    fn parse_item(&mut self) -> Result<Item, ParseError> {
        // Parser les attributs
        let attributes = self.parse_attributes()?;

        match &self.peek().token_type {
            TokenType::Fn => Ok(Item::Function(self.parse_function(attributes)?)),
            TokenType::Struct => Ok(Item::Struct(self.parse_struct(attributes)?)),
            TokenType::Trait => Ok(Item::Trait(self.parse_trait()?)),
            TokenType::Impl => Ok(Item::Implementation(self.parse_implementation()?)),
            TokenType::Type => Ok(Item::TypeAlias(self.parse_type_alias()?)),
            TokenType::Const => Ok(Item::Constant(self.parse_constant()?)),
            TokenType::Use => Ok(Item::Use(self.parse_use_declaration()?)),
            _ => Err(self.error("Expected item (function, struct, trait, impl, type, const, or use)")),
        }
    }

    /// Parse une déclaration use
    fn parse_use_declaration(&mut self) -> Result<UseDeclaration, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Use, "Expected 'use'")?;

        let mut path = Vec::new();
        let mut is_wildcard = false;

        // Parser le chemin
        loop {
            if let TokenType::Identifier(name) = &self.peek().token_type {
                path.push(name.clone());
                self.advance();
            } else {
                return Err(self.error("Expected identifier in use path"));
            }

            if self.match_token(TokenType::DoubleColon) {
                if self.match_token(TokenType::Star) {
                    is_wildcard = true;
                    break;
                }
            } else {
                break;
            }
        }

        self.consume(TokenType::Semicolon, "Expected ';' after use declaration")?;

        Ok(UseDeclaration {
            path,
            is_wildcard,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse les attributs
    fn parse_attributes(&mut self) -> Result<Vec<Attribute>, ParseError> {
        let mut attributes = Vec::new();

        while let TokenType::Attribute(name) = &self.peek().token_type {
            let start = self.peek().span.start;
            let attr_name = name.clone();
            self.advance();

            let mut args = Vec::new();

            // Parser les arguments si présents
            if self.match_token(TokenType::LParen) {
                loop {
                    if self.check(TokenType::RParen) {
                        break;
                    }

                    let arg = match &self.peek().token_type {
                        TokenType::StringLiteral(s) => {
                            let val = s.clone();
                            self.advance();
                            AttributeArg::String(val)
                        }
                        TokenType::IntegerLiteral(i) => {
                            let val = i.clone();
                            self.advance();
                            AttributeArg::Integer(val)
                        }
                        TokenType::Identifier(id) => {
                            let val = id.clone();
                            self.advance();
                            AttributeArg::Identifier(val)
                        }
                        _ => return Err(self.error("Expected attribute argument")),
                    };

                    args.push(arg);

                    if !self.match_token(TokenType::Comma) {
                        break;
                    }
                }

                self.consume(TokenType::RParen, "Expected ')' after attribute arguments")?;
            }

            attributes.push(Attribute {
                name: attr_name,
                args,
                span: Span { start, end: self.previous().span.end },
            });
        }

        Ok(attributes)
    }

    /// Parse une fonction
    fn parse_function(&mut self, attributes: Vec<Attribute>) -> Result<Function, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Fn, "Expected 'fn'")?;

        let name = self.consume_identifier("Expected function name")?;

        // Paramètres génériques
        let generic_params = if self.match_token(TokenType::Lt) {
            self.parse_generic_params()?
        } else {
            Vec::new()
        };

        // Paramètres
        self.consume(TokenType::LParen, "Expected '(' after function name")?;
        let parameters = self.parse_parameters()?;
        self.consume(TokenType::RParen, "Expected ')' after parameters")?;

        // Type de retour
        let return_type = if self.match_token(TokenType::Arrow) {
            Some(self.parse_type()?)
        } else {
            None
        };

        // Corps
        let body = self.parse_block()?;

        Ok(Function {
            attributes,
            name,
            generic_params,
            parameters,
            return_type,
            body,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse les paramètres génériques
    fn parse_generic_params(&mut self) -> Result<Vec<GenericParam>, ParseError> {
        let mut params = Vec::new();

        loop {
            if self.check(TokenType::Gt) {
                break;
            }

            if self.match_token(TokenType::Const) {
                // Paramètre const
                let name = self.consume_identifier("Expected const parameter name")?;
                self.consume(TokenType::Colon, "Expected ':' after const parameter name")?;
                let type_ = self.parse_type()?;

                params.push(GenericParam::Const { name, type_ });
            } else {
                // Paramètre de type
                let name = self.consume_identifier("Expected type parameter name")?;
                let bound = if self.match_token(TokenType::Colon) {
                    Some(self.consume_identifier("Expected type bound")?)
                } else {
                    None
                };

                params.push(GenericParam::Type { name, bound });
            }

            if !self.match_token(TokenType::Comma) {
                break;
            }
        }

        self.consume(TokenType::Gt, "Expected '>' after generic parameters")?;

        Ok(params)
    }

    /// Parse les paramètres de fonction
    fn parse_parameters(&mut self) -> Result<Vec<Parameter>, ParseError> {
        let mut params = Vec::new();

        loop {
            if self.check(TokenType::RParen) {
                break;
            }

            let start = self.peek().span.start;
            let mut is_ref = false;
            let mut is_mut = false;

            // Vérifier &
            if self.match_token(TokenType::Ampersand) {
                is_ref = true;
                if self.match_token(TokenType::Mut) {
                    is_mut = true;
                }
            } else if self.match_token(TokenType::Mut) {
                is_mut = true;
            }

            let name = self.consume_identifier("Expected parameter name")?;
            self.consume(TokenType::Colon, "Expected ':' after parameter name")?;
            let type_ = self.parse_type()?;

            params.push(Parameter {
                name,
                type_,
                is_mut,
                is_ref,
                span: Span { start, end: self.previous().span.end },
            });

            if !self.match_token(TokenType::Comma) {
                break;
            }
        }

        Ok(params)
    }

    /// Parse une structure
    fn parse_struct(&mut self, attributes: Vec<Attribute>) -> Result<Struct, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Struct, "Expected 'struct'")?;

        let name = self.consume_identifier("Expected struct name")?;

        let generic_params = if self.match_token(TokenType::Lt) {
            self.parse_generic_params()?
        } else {
            Vec::new()
        };

        self.consume(TokenType::LBrace, "Expected '{' after struct name")?;

        let mut fields = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            let field_attrs = self.parse_attributes()?;
            let field_start = self.peek().span.start;
            let field_name = self.consume_identifier("Expected field name")?;
            self.consume(TokenType::Colon, "Expected ':' after field name")?;
            let field_type = self.parse_type()?;

            fields.push(StructField {
                attributes: field_attrs,
                name: field_name,
                type_: field_type,
                span: Span { start: field_start, end: self.previous().span.end },
            });

            if !self.match_token(TokenType::Comma) {
                break;
            }
        }

        self.consume(TokenType::RBrace, "Expected '}' after struct fields")?;

        Ok(Struct {
            attributes,
            name,
            generic_params,
            fields,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse un trait
    fn parse_trait(&mut self) -> Result<Trait, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Trait, "Expected 'trait'")?;

        let name = self.consume_identifier("Expected trait name")?;

        self.consume(TokenType::LBrace, "Expected '{' after trait name")?;

        let mut items = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            let item_start = self.peek().span.start;
            self.consume(TokenType::Fn, "Expected 'fn' in trait")?;

            let fn_name = self.consume_identifier("Expected function name")?;

            self.consume(TokenType::LParen, "Expected '(' after function name")?;
            let parameters = self.parse_parameters()?;
            self.consume(TokenType::RParen, "Expected ')' after parameters")?;

            let return_type = if self.match_token(TokenType::Arrow) {
                Some(self.parse_type()?)
            } else {
                None
            };

            self.consume(TokenType::Semicolon, "Expected ';' after trait function signature")?;

            items.push(TraitItem::Function {
                name: fn_name,
                parameters,
                return_type,
                span: Span { start: item_start, end: self.previous().span.end },
            });
        }

        self.consume(TokenType::RBrace, "Expected '}' after trait items")?;

        Ok(Trait {
            name,
            items,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une implémentation
    fn parse_implementation(&mut self) -> Result<Implementation, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Impl, "Expected 'impl'")?;

        let trait_name = self.consume_identifier("Expected trait name")?;

        self.consume(TokenType::For, "Expected 'for' after trait name")?;

        let type_ = self.parse_type()?;

        self.consume(TokenType::LBrace, "Expected '{' after impl declaration")?;

        let mut items = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            let attrs = self.parse_attributes()?;
            items.push(self.parse_function(attrs)?);
        }

        self.consume(TokenType::RBrace, "Expected '}' after impl items")?;

        Ok(Implementation {
            trait_name,
            type_,
            items,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse un alias de type
    fn parse_type_alias(&mut self) -> Result<TypeAlias, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Type, "Expected 'type'")?;

        let name = self.consume_identifier("Expected type alias name")?;

        self.consume(TokenType::Assign, "Expected '=' after type name")?;

        let type_ = self.parse_type()?;

        self.consume(TokenType::Semicolon, "Expected ';' after type alias")?;

        Ok(TypeAlias {
            name,
            type_,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une constante
    fn parse_constant(&mut self) -> Result<Constant, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Const, "Expected 'const'")?;

        let name = self.consume_identifier("Expected constant name")?;

        self.consume(TokenType::Colon, "Expected ':' after constant name")?;

        let type_ = self.parse_type()?;

        self.consume(TokenType::Assign, "Expected '=' after constant type")?;

        let value = self.parse_expression()?;

        self.consume(TokenType::Semicolon, "Expected ';' after constant value")?;

        Ok(Constant {
            name,
            type_,
            value,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse un type
    fn parse_type(&mut self) -> Result<Type, ParseError> {
        let start = self.peek().span.start;

        // Référence
        if self.match_token(TokenType::Ampersand) {
            let is_mut = self.match_token(TokenType::Mut);
            let inner = Box::new(self.parse_type()?);
            return Ok(Type::Reference {
                is_mut,
                inner,
                span: Span { start, end: self.previous().span.end },
            });
        }

        // Pointeur
        if self.match_token(TokenType::Star) {
            let is_mut = self.match_token(TokenType::Mut);
            let inner = Box::new(self.parse_type()?);
            return Ok(Type::Pointer {
                is_mut,
                inner,
                span: Span { start, end: self.previous().span.end },
            });
        }

        // Tableau
        if self.match_token(TokenType::LBracket) {
            let element_type = Box::new(self.parse_type()?);

            if self.match_token(TokenType::Semicolon) {
                // Array avec taille
                let size = if let TokenType::IntegerLiteral(n) = &self.peek().token_type {
                    ArraySize::Literal(n.clone())
                } else if let TokenType::Identifier(n) = &self.peek().token_type {
                    ArraySize::Const(n.clone())
                } else {
                    return Err(self.error("Expected array size"));
                };
                self.advance();

                self.consume(TokenType::RBracket, "Expected ']' after array size")?;

                return Ok(Type::Array {
                    element_type,
                    size,
                    span: Span { start, end: self.previous().span.end },
                });
            } else {
                // Slice
                self.consume(TokenType::RBracket, "Expected ']' after slice type")?;

                return Ok(Type::Slice {
                    element_type,
                    span: Span { start, end: self.previous().span.end },
                });
            }
        }

        // Never type
        if self.match_token(TokenType::Bang) {
            return Ok(Type::Never(Span { start, end: self.previous().span.end }));
        }

        // Types primitifs et nommés
        match &self.peek().token_type {
            TokenType::U8 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::U8, Span { start, end: self.previous().span.end }))
            }
            TokenType::U16 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::U16, Span { start, end: self.previous().span.end }))
            }
            TokenType::U32 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::U32, Span { start, end: self.previous().span.end }))
            }
            TokenType::U64 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::U64, Span { start, end: self.previous().span.end }))
            }
            TokenType::U128 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::U128, Span { start, end: self.previous().span.end }))
            }
            TokenType::USize => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::USize, Span { start, end: self.previous().span.end }))
            }
            TokenType::I8 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::I8, Span { start, end: self.previous().span.end }))
            }
            TokenType::I16 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::I16, Span { start, end: self.previous().span.end }))
            }
            TokenType::I32 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::I32, Span { start, end: self.previous().span.end }))
            }
            TokenType::I64 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::I64, Span { start, end: self.previous().span.end }))
            }
            TokenType::I128 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::I128, Span { start, end: self.previous().span.end }))
            }
            TokenType::ISize => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::ISize, Span { start, end: self.previous().span.end }))
            }
            TokenType::F32 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::F32, Span { start, end: self.previous().span.end }))
            }
            TokenType::F64 => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::F64, Span { start, end: self.previous().span.end }))
            }
            TokenType::Str => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::Str, Span { start, end: self.previous().span.end }))
            }
            TokenType::Bool => {
                self.advance();
                Ok(Type::Primitive(PrimitiveType::Bool, Span { start, end: self.previous().span.end }))
            }
            TokenType::Void => {
                self.advance();
                Ok(Type::Void(Span { start, end: self.previous().span.end }))
            }
            
            // Unités scientifiques
            TokenType::Meter | TokenType::Second | TokenType::Kilogram |
            TokenType::Newton | TokenType::Joule | TokenType::Pascal => {
                self.parse_unit_type(start)
            }
            
            // Types génériques/nommés
            TokenType::Identifier(name) => {
                let type_name = name.clone();
                self.advance();

                // Vérifier les arguments génériques
                let args = if self.match_token(TokenType::Lt) {
                    self.parse_generic_args()?
                } else {
                    Vec::new()
                };

                // Vérifier qualifié @ address
                if self.match_token(TokenType::At) {
                    if let TokenType::IntegerLiteral(addr) = &self.peek().token_type {
                        let address = addr.clone();
                        self.advance();
                        
                        return Ok(Type::Qualified {
                            type_: Box::new(Type::Generic {
                                name: type_name,
                                args,
                                span: Span { start, end: self.previous().span.end },
                            }),
                            address,
                            span: Span { start, end: self.previous().span.end },
                        });
                    }
                }

                Ok(Type::Generic {
                    name: type_name,
                    args,
                    span: Span { start, end: self.previous().span.end },
                })
            }

            _ => Err(self.error("Expected type")),
        }
    }

    /// Parse un type d'unité scientifique
    fn parse_unit_type(&mut self, start: crate::lexer::Position) -> Result<Type, ParseError> {
        let base_unit = match &self.peek().token_type {
            TokenType::Meter => SimpleUnit::Meter,
            TokenType::Second => SimpleUnit::Second,
            TokenType::Kilogram => SimpleUnit::Kilogram,
            TokenType::Newton => SimpleUnit::Newton,
            TokenType::Joule => SimpleUnit::Joule,
            TokenType::Pascal => SimpleUnit::Pascal,
            _ => return Err(self.error("Expected unit type")),
        };
        self.advance();

        let mut unit = UnitType::Simple(base_unit);

        // Vérifier les opérations sur les unités
        loop {
            if self.match_token(TokenType::Slash) {
                let right = self.parse_simple_unit()?;
                unit = UnitType::Composite(Box::new(unit), UnitOp::Divide, Box::new(right));
            } else if self.match_token(TokenType::Star) {
                let right = self.parse_simple_unit()?;
                unit = UnitType::Composite(Box::new(unit), UnitOp::Multiply, Box::new(right));
            } else if self.match_token(TokenType::Superscript2) {
                unit = UnitType::Power(Box::new(unit), 2);
            } else if self.match_token(TokenType::Superscript3) {
                unit = UnitType::Power(Box::new(unit), 3);
            } else {
                break;
            }
        }

        Ok(Type::Unit(unit, Span { start, end: self.previous().span.end }))
    }

    /// Parse une unité simple
    fn parse_simple_unit(&mut self) -> Result<UnitType, ParseError> {
        let unit = match &self.peek().token_type {
            TokenType::Meter => SimpleUnit::Meter,
            TokenType::Second => SimpleUnit::Second,
            TokenType::Kilogram => SimpleUnit::Kilogram,
            TokenType::Newton => SimpleUnit::Newton,
            TokenType::Joule => SimpleUnit::Joule,
            TokenType::Pascal => SimpleUnit::Pascal,
            _ => return Err(self.error("Expected unit type")),
        };
        self.advance();

        Ok(UnitType::Simple(unit))
    }

    /// Parse les arguments génériques
    fn parse_generic_args(&mut self) -> Result<Vec<GenericArg>, ParseError> {
        let mut args = Vec::new();

        loop {
            if self.check(TokenType::Gt) {
                break;
            }

            // Essayer de parser comme un type d'abord
            if let TokenType::IntegerLiteral(n) = &self.peek().token_type {
                args.push(GenericArg::Const(n.clone()));
                self.advance();
            } else {
                let type_ = self.parse_type()?;
                args.push(GenericArg::Type(type_));
            }

            if !self.match_token(TokenType::Comma) {
                break;
            }
        }

        self.consume(TokenType::Gt, "Expected '>' after generic arguments")?;

        Ok(args)
    }

    /// Parse un bloc
    fn parse_block(&mut self) -> Result<Block, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::LBrace, "Expected '{'")?;

        let mut statements = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }

        self.consume(TokenType::RBrace, "Expected '}'")?;

        Ok(Block {
            statements,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction
    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        // Return
        if self.match_token(TokenType::Return) {
            return self.parse_return_statement();
        }

        // If
        if self.check(TokenType::If) {
            return self.parse_if_statement();
        }

        // For
        if self.check(TokenType::For) {
            return self.parse_for_statement();
        }

        // Parallel for
        if self.check(TokenType::Parallel) {
            return self.parse_parallel_for_statement();
        }

        // Loop
        if self.check(TokenType::Loop) {
            return self.parse_loop_statement();
        }

        // Match
        if self.check(TokenType::Match) {
            return self.parse_match_statement();
        }

        // Unsafe
        if self.check(TokenType::Unsafe) {
            return self.parse_unsafe_statement();
        }

        // Asm
        if self.check(TokenType::Asm) {
            return self.parse_asm_statement();
        }

        // Let ou mut
        let attributes = self.parse_attributes()?;
        
        if self.match_token(TokenType::Let) || self.check(TokenType::Mut) {
            return self.parse_let_statement(attributes);
        }

        // Expression statement
        self.parse_expression_statement()
    }

    /// Parse une instruction let
    fn parse_let_statement(&mut self, attributes: Vec<Attribute>) -> Result<Statement, ParseError> {
        let start = self.previous().span.start;
        let is_mut = if self.match_token(TokenType::Mut) {
            true
        } else {
            false
        };

        let name = self.consume_identifier("Expected variable name")?;

        let type_ = if self.match_token(TokenType::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };

        let value = if self.match_token(TokenType::Assign) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        self.consume(TokenType::Semicolon, "Expected ';' after let statement")?;

        Ok(Statement::Let {
            attributes,
            name,
            type_,
            value,
            is_mut,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction return
    fn parse_return_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.previous().span.start;

        let value = if !self.check(TokenType::Semicolon) {
            Some(self.parse_expression()?)
        } else {
            None
        };

        self.consume(TokenType::Semicolon, "Expected ';' after return")?;

        Ok(Statement::Return {
            value,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction if
    fn parse_if_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::If, "Expected 'if'")?;

        let condition = self.parse_expression()?;
        let then_block = self.parse_block()?;

        let else_block = if self.match_token(TokenType::Else) {
            Some(self.parse_block()?)
        } else {
            None
        };

        Ok(Statement::If {
            condition,
            then_block,
            else_block,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction for
    fn parse_for_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::For, "Expected 'for'")?;

        let variable = self.consume_identifier("Expected loop variable")?;

        self.consume(TokenType::In, "Expected 'in' after loop variable")?;

        let range = self.parse_expression()?;

        let body = self.parse_block()?;

        Ok(Statement::For {
            variable,
            range,
            body,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction parallel for
    fn parse_parallel_for_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Parallel, "Expected 'parallel'")?;
        self.consume(TokenType::For, "Expected 'for' after 'parallel'")?;

        let variable = self.consume_identifier("Expected loop variable")?;

        self.consume(TokenType::In, "Expected 'in' after loop variable")?;

        let range = self.parse_expression()?;

        let body = self.parse_block()?;

        Ok(Statement::ParallelFor {
            variable,
            range,
            body,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction loop
    fn parse_loop_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Loop, "Expected 'loop'")?;

        let body = self.parse_block()?;

        Ok(Statement::Loop {
            body,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction match
    fn parse_match_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Match, "Expected 'match'")?;

        let expr = self.parse_expression()?;

        self.consume(TokenType::LBrace, "Expected '{' after match expression")?;

        let mut arms = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            arms.push(self.parse_match_arm()?);
        }

        self.consume(TokenType::RBrace, "Expected '}' after match arms")?;

        Ok(Statement::Match {
            expr,
            arms,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse un bras de match
    fn parse_match_arm(&mut self) -> Result<MatchArm, ParseError> {
        let start = self.peek().span.start;

        // Parser le pattern
        let pattern = if self.match_token(TokenType::Ok) {
            self.consume(TokenType::LParen, "Expected '(' after Ok")?;
            let var = self.consume_identifier("Expected variable name")?;
            self.consume(TokenType::RParen, "Expected ')' after variable")?;
            Pattern::Ok(var)
        } else if self.match_token(TokenType::Err) {
            self.consume(TokenType::LParen, "Expected '(' after Err")?;
            
            let mut path = Vec::new();
            loop {
                path.push(self.consume_identifier("Expected error type")?);
                if !self.match_token(TokenType::DoubleColon) {
                    break;
                }
            }
            
            self.consume(TokenType::RParen, "Expected ')' after error type")?;
            Pattern::Err(path)
        } else {
            return Err(self.error("Expected pattern (Ok or Err)"));
        };

        self.consume(TokenType::FatArrow, "Expected '=>' after pattern")?;

        // Parser le corps
        let body = if let TokenType::Identifier(name) = &self.peek().token_type {
            let fn_name = name.clone();
            self.advance();
            
            self.consume(TokenType::LParen, "Expected '(' after function name")?;
            
            let mut args = Vec::new();
            if !self.check(TokenType::RParen) {
                loop {
                    args.push(self.parse_expression()?);
                    if !self.match_token(TokenType::Comma) {
                        break;
                    }
                }
            }
            
            self.consume(TokenType::RParen, "Expected ')' after arguments")?;
            
            MatchBody::FunctionCall(fn_name, args)
        } else {
            MatchBody::Expression(self.parse_expression()?)
        };

        self.match_token(TokenType::Comma); // Optionnel

        Ok(MatchArm {
            pattern,
            body,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction unsafe
    fn parse_unsafe_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Unsafe, "Expected 'unsafe'")?;

        let block = self.parse_block()?;

        Ok(Statement::Unsafe {
            block,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction asm
    fn parse_asm_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.peek().span.start;
        self.consume(TokenType::Asm, "Expected 'asm'")?;
        self.consume(TokenType::Bang, "Expected '!' after 'asm'")?;
        self.consume(TokenType::LParen, "Expected '(' after 'asm!'")?;

        let mut instructions = Vec::new();

        loop {
            if let TokenType::StringLiteral(s) = &self.peek().token_type {
                instructions.push(s.clone());
                self.advance();
            } else {
                return Err(self.error("Expected string literal in asm"));
            }

            if !self.match_token(TokenType::Comma) {
                break;
            }
        }

        self.consume(TokenType::RParen, "Expected ')' after asm instructions")?;
        self.consume(TokenType::Semicolon, "Expected ';' after asm statement")?;

        Ok(Statement::Asm {
            instructions,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une instruction d'expression
    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.peek().span.start;
        let expr = self.parse_expression()?;
        self.consume(TokenType::Semicolon, "Expected ';' after expression")?;

        Ok(Statement::Expression {
            expr,
            span: Span { start, end: self.previous().span.end },
        })
    }

    /// Parse une expression
    fn parse_expression(&mut self) -> Result<Expression, ParseError> {
        self.parse_assignment()
    }

    /// Parse une assignation
    fn parse_assignment(&mut self) -> Result<Expression, ParseError> {
        let expr = self.parse_logical_or()?;

        if let Some(op) = self.match_assignment_op() {
            let start = expr.span().start;
            let value = Box::new(self.parse_assignment()?);
            return Ok(Expression::Assignment {
                target: Box::new(expr),
                op,
                value,
                span: Span { start, end: self.previous().span.end },
            });
        }

        Ok(expr)
    }

    /// Vérifier les opérateurs d'assignation
    fn match_assignment_op(&mut self) -> Option<AssignOp> {
        if self.match_token(TokenType::Assign) {
            Some(AssignOp::Assign)
        } else if self.match_token(TokenType::PlusAssign) {
            Some(AssignOp::AddAssign)
        } else if self.match_token(TokenType::MinusAssign) {
            Some(AssignOp::SubAssign)
        } else if self.match_token(TokenType::StarAssign) {
            Some(AssignOp::MulAssign)
        } else if self.match_token(TokenType::SlashAssign) {
            Some(AssignOp::DivAssign)
        } else {
            None
        }
    }

    /// Parse OR logique
    fn parse_logical_or(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_logical_and()?;

        while self.match_token(TokenType::Or) {
            let start = expr.span().start;
            let right = Box::new(self.parse_logical_and()?);
            expr = Expression::Binary {
                left: Box::new(expr),
                op: BinaryOp::Or,
                right,
                span: Span { start, end: self.previous().span.end },
            };
        }

        Ok(expr)
    }

    /// Parse AND logique
    fn parse_logical_and(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_equality()?;

        while self.match_token(TokenType::And) {
            let start = expr.span().start;
            let right = Box::new(self.parse_equality()?);
            expr = Expression::Binary {
                left: Box::new(expr),
                op: BinaryOp::And,
                right,
                span: Span { start, end: self.previous().span.end },
            };
        }

        Ok(expr)
    }

    /// Parse égalité
    fn parse_equality(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_comparison()?;

        while let Some(op) = self.match_equality_op() {
            let start = expr.span().start;
            let right = Box::new(self.parse_comparison()?);
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right,
                span: Span { start, end: self.previous().span.end },
            };
        }

        Ok(expr)
    }

    fn match_equality_op(&mut self) -> Option<BinaryOp> {
        if self.match_token(TokenType::Eq) {
            Some(BinaryOp::Eq)
        } else if self.match_token(TokenType::Ne) {
            Some(BinaryOp::Ne)
        } else {
            None
        }
    }

    /// Parse comparaison
    fn parse_comparison(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_range()?;

        while let Some(op) = self.match_comparison_op() {
            let start = expr.span().start;
            let right = Box::new(self.parse_range()?);
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right,
                span: Span { start, end: self.previous().span.end },
            };
        }

        Ok(expr)
    }

    fn match_comparison_op(&mut self) -> Option<BinaryOp> {
        if self.match_token(TokenType::Lt) {
            Some(BinaryOp::Lt)
        } else if self.match_token(TokenType::Le) {
            Some(BinaryOp::Le)
        } else if self.match_token(TokenType::Gt) {
            Some(BinaryOp::Gt)
        } else if self.match_token(TokenType::Ge) {
            Some(BinaryOp::Ge)
        } else {
            None
        }
    }

    /// Parse range
    fn parse_range(&mut self) -> Result<Expression, ParseError> {
        let expr = self.parse_term()?;

        if self.match_token(TokenType::DotDot) {
            let start = expr.span().start;
            let end = Box::new(self.parse_term()?);
            return Ok(Expression::Range {
                start: Box::new(expr),
                end,
                span: Span { start, end: self.previous().span.end },
            });
        }

        Ok(expr)
    }

    /// Parse addition/soustraction
    fn parse_term(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_factor()?;

        while let Some(op) = self.match_term_op() {
            let start = expr.span().start;
            let right = Box::new(self.parse_factor()?);
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right,
                span: Span { start, end: self.previous().span.end },
            };
        }

        Ok(expr)
    }

    fn match_term_op(&mut self) -> Option<BinaryOp> {
        if self.match_token(TokenType::Plus) {
            Some(BinaryOp::Add)
        } else if self.match_token(TokenType::Minus) {
            Some(BinaryOp::Sub)
        } else {
            None
        }
    }

    /// Parse multiplication/division
    fn parse_factor(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_cast()?;

        while let Some(op) = self.match_factor_op() {
            let start = expr.span().start;
            let right = Box::new(self.parse_cast()?);
            expr = Expression::Binary {
                left: Box::new(expr),
                op,
                right,
                span: Span { start, end: self.previous().span.end },
            };
        }

        Ok(expr)
    }

    fn match_factor_op(&mut self) -> Option<BinaryOp> {
        if self.match_token(TokenType::Star) {
            Some(BinaryOp::Mul)
        } else if self.match_token(TokenType::Slash) {
            Some(BinaryOp::Div)
        } else if self.match_token(TokenType::Percent) {
            Some(BinaryOp::Mod)
        } else {
            None
        }
    }

    /// Parse cast
    fn parse_cast(&mut self) -> Result<Expression, ParseError> {
        let expr = self.parse_unary()?;

        if self.match_token(TokenType::As) {
            let start = expr.span().start;
            let type_ = self.parse_type()?;
            return Ok(Expression::Cast {
                expr: Box::new(expr),
                type_,
                span: Span { start, end: self.previous().span.end },
            });
        }

        Ok(expr)
    }

    /// Parse unaire
    fn parse_unary(&mut self) -> Result<Expression, ParseError> {
        if let Some(op) = self.match_unary_op() {
            let start = self.previous().span.start;
            let expr = Box::new(self.parse_unary()?);
            return Ok(Expression::Unary {
                op,
                expr,
                span: Span { start, end: self.previous().span.end },
            });
        }

        self.parse_postfix()
    }

    fn match_unary_op(&mut self) -> Option<UnaryOp> {
        if self.match_token(TokenType::Minus) {
            Some(UnaryOp::Neg)
        } else if self.match_token(TokenType::Not) {
            Some(UnaryOp::Not)
        } else if self.match_token(TokenType::Star) {
            Some(UnaryOp::Deref)
        } else if self.match_token(TokenType::Ampersand) {
            if self.match_token(TokenType::Mut) {
                Some(UnaryOp::RefMut)
            } else {
                Some(UnaryOp::Ref)
            }
        } else {
            None
        }
    }

    /// Parse postfix (appels, accès, indexation)
    fn parse_postfix(&mut self) -> Result<Expression, ParseError> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.match_token(TokenType::LParen) {
                // Appel de fonction
                let start = expr.span().start;
                let mut args = Vec::new();

                if !self.check(TokenType::RParen) {
                    loop {
                        args.push(self.parse_expression()?);
                        if !self.match_token(TokenType::Comma) {
                            break;
                        }
                    }
                }

                self.consume(TokenType::RParen, "Expected ')' after arguments")?;

                // Vérifier si c'est un appel de méthode ou de fonction
                expr = if let Expression::FieldAccess { object, field, .. } = expr {
                    Expression::MethodCall {
                        object,
                        method: field,
                        args,
                        span: Span { start, end: self.previous().span.end },
                    }
                } else if let Expression::Identifier { name, .. } = expr {
                    Expression::FunctionCall {
                        name,
                        args,
                        span: Span { start, end: self.previous().span.end },
                    }
                } else {
                    return Err(self.error("Invalid function call"));
                };

            } else if self.match_token(TokenType::Dot) {
                // Accès à un champ
                let start = expr.span().start;
                let field = self.consume_identifier("Expected field name after '.'")?;
                expr = Expression::FieldAccess {
                    object: Box::new(expr),
                    field,
                    span: Span { start, end: self.previous().span.end },
                };

            } else if self.match_token(TokenType::LBracket) {
                // Indexation
                let start = expr.span().start;
                let index = Box::new(self.parse_expression()?);
                self.consume(TokenType::RBracket, "Expected ']' after index")?;
                expr = Expression::Index {
                    array: Box::new(expr),
                    index,
                    span: Span { start, end: self.previous().span.end },
                };

            } else {
                break;
            }
        }

        Ok(expr)
    }

    /// Parse primaire
    fn parse_primary(&mut self) -> Result<Expression, ParseError> {
        let start = self.peek().span.start;

        // Littéraux
        if let TokenType::IntegerLiteral(n) = &self.peek().token_type {
            let value = n.clone();
            self.advance();
            return Ok(Expression::Literal {
                value: Literal::Integer(value),
                span: Span { start, end: self.previous().span.end },
            });
        }

        if let TokenType::FloatLiteral(f) = &self.peek().token_type {
            let value = f.clone();
            self.advance();
            return Ok(Expression::Literal {
                value: Literal::Float(value),
                span: Span { start, end: self.previous().span.end },
            });
        }

        if let TokenType::StringLiteral(s) = &self.peek().token_type {
            let value = s.clone();
            self.advance();
            return Ok(Expression::Literal {
                value: Literal::String(value),
                span: Span { start, end: self.previous().span.end },
            });
        }

        // Parenthèses
        if self.match_token(TokenType::LParen) {
            let expr = self.parse_expression()?;
            self.consume(TokenType::RParen, "Expected ')' after expression")?;
            return Ok(expr);
        }

        // Tableau
        if self.match_token(TokenType::LBracket) {
            let mut elements = Vec::new();

            if !self.check(TokenType::RBracket) {
                loop {
                    elements.push(self.parse_expression()?);
                    if !self.match_token(TokenType::Comma) {
                        break;
                    }
                }
            }

            self.consume(TokenType::RBracket, "Expected ']' after array elements")?;

            return Ok(Expression::Array {
                elements,
                span: Span { start, end: self.previous().span.end },
            });
        }

        // Lambda
        if self.match_token(TokenType::Pipe) {
            self.consume(TokenType::Pipe, "Expected '||' for lambda")?;
            let body = self.parse_block()?;
            return Ok(Expression::Lambda {
                body,
                span: Span { start, end: self.previous().span.end },
            });
        }

        // Ok/Err
        if self.match_token(TokenType::Ok) {
            self.consume(TokenType::LParen, "Expected '(' after Ok")?;
            let value = Box::new(self.parse_expression()?);
            self.consume(TokenType::RParen, "Expected ')' after Ok value")?;
            return Ok(Expression::Result {
                variant: ResultVariant::Ok,
                value,
                span: Span { start, end: self.previous().span.end },
            });
        }

        if self.match_token(TokenType::Err) {
            self.consume(TokenType::LParen, "Expected '(' after Err")?;
            let value = Box::new(self.parse_expression()?);
            self.consume(TokenType::RParen, "Expected ')' after Err value")?;
            return Ok(Expression::Result {
                variant: ResultVariant::Err,
                value,
                span: Span { start, end: self.previous().span.end },
            });
        }

        // Identifiant ou chemin
        if let TokenType::Identifier(name) = &self.peek().token_type {
            let first = name.clone();
            self.advance();

            // Vérifier si c'est un chemin qualifié
            if self.match_token(TokenType::DoubleColon) {
                let mut segments = vec![first];
                loop {
                    segments.push(self.consume_identifier("Expected identifier in path")?);
                    if !self.match_token(TokenType::DoubleColon) {
                        break;
                    }
                }

                return Ok(Expression::Path {
                    segments,
                    span: Span { start, end: self.previous().span.end },
                });
            }

            return Ok(Expression::Identifier {
                name: first,
                span: Span { start, end: self.previous().span.end },
            });
        }

        Err(self.error("Expected expression"))
    }

    /// Utilitaires
    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek().token_type, TokenType::Eof)
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn check(&self, token_type: TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }
        std::mem::discriminant(&self.peek().token_type) == std::mem::discriminant(&token_type)
    }

    fn match_token(&mut self, token_type: TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<(), ParseError> {
        if self.check(token_type) {
            self.advance();
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    fn consume_identifier(&mut self, message: &str) -> Result<String, ParseError> {
        if let TokenType::Identifier(name) = &self.peek().token_type {
            let name = name.clone();
            self.advance();
            Ok(name)
        } else {
            Err(self.error(message))
        }
    }

    fn is_program_attribute(&self) -> bool {
        matches!(self.peek().token_type, TokenType::ProgramAttr(_))
    }

    fn error(&self, message: &str) -> ParseError {
        ParseError {
            message: message.to_string(),
            span: self.peek().span,
        }
    }
}

// Extension trait pour obtenir le span des expressions
impl Expression {
    pub fn span(&self) -> Span {
        match self {
            Expression::Literal { span, .. } => *span,
            Expression::Identifier { span, .. } => *span,
            Expression::Path { span, .. } => *span,
            Expression::Binary { span, .. } => *span,
            Expression::Unary { span, .. } => *span,
            Expression::Assignment { span, .. } => *span,
            Expression::FunctionCall { span, .. } => *span,
            Expression::MethodCall { span, .. } => *span,
            Expression::FieldAccess { span, .. } => *span,
            Expression::Index { span, .. } => *span,
            Expression::Array { span, .. } => *span,
            Expression::Range { span, .. } => *span,
            Expression::Cast { span, .. } => *span,
            Expression::Lambda { span, .. } => *span,
            Expression::Result { span, .. } => *span,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    #[test]
    fn test_parse_simple_function() {
        let code = r#"
            fn add(a: u32, b: u32) -> u32 {
                return a + b;
            }
        "#;

        let mut lexer = Lexer::new(code);
        let tokens = lexer.tokenize().unwrap();
        
        let mut parser = Parser::new(tokens);
        let result = parser.parse();

        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_struct() {
        let code = r#"
            struct Point {
                x: f64,
                y: f64,
            }
        "#;

        let mut lexer = Lexer::new(code);
        let tokens = lexer.tokenize().unwrap();
        
        let mut parser = Parser::new(tokens);
        let result = parser.parse();

        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_with_attributes() {
        let code = r#"
            @inline
            fn calculate() -> u32 {
                return 42;
            }
        "#;

        let mut lexer = Lexer::new(code);
        let tokens = lexer.tokenize().unwrap();
        
        let mut parser = Parser::new(tokens);
        let result = parser.parse();

        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_scientific_units() {
        let code = r#"
            fn speed(distance: meter, time: second) -> meter/second {
                return distance / time;
            }
        "#;

        let mut lexer = Lexer::new(code);
        let tokens = lexer.tokenize().unwrap();
        
        let mut parser = Parser::new(tokens);
        let result = parser.parse();

        assert!(result.is_ok());
    }
}
