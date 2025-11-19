// lexer.rs - A.S.T.R.A.L Lexical Analyzer

use std::fmt;

/// Position dans le code source
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

impl Position {
    pub fn new() -> Self {
        Position {
            line: 1,
            column: 1,
            offset: 0,
        }
    }
}

/// Span - représente une zone dans le code source
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

/// Types de tokens
#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Mots-clés
    Fn,
    Let,
    Mut,
    Const,
    Type,
    Struct,
    Trait,
    Impl,
    For,
    If,
    Else,
    Match,
    Loop,
    While,
    In,
    Parallel,
    Return,
    Use,
    Unsafe,
    Asm,
    As,
    Void,

    // Types primitifs
    U8, U16, U32, U64, U128, USize,
    I8, I16, I32, I64, I128, ISize,
    F32, F64,
    Str,
    Bool,

    // Unités scientifiques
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

    // Types spéciaux
    Vec3,
    WaveFunction,
    Tensor,
    Matrix,
    PhantomData,

    // Result/Option patterns
    Ok,
    Err,

    // Identifiants
    Identifier(String),
    
    // Littéraux
    IntegerLiteral(String),
    FloatLiteral(String),
    StringLiteral(String),
    
    // Opérateurs
    Plus,           // +
    Minus,          // -
    Star,           // *
    Slash,          // /
    Percent,        // %
    
    Eq,             // ==
    Ne,             // !=
    Lt,             // 
    Le,             // <=
    Gt,             // >
    Ge,             // >=
    
    And,            // &&
    Or,             // ||
    Not,            // !
    
    Assign,         // =
    PlusAssign,     // +=
    MinusAssign,    // -=
    StarAssign,     // *=
    SlashAssign,    // /=
    
    Arrow,          // ->
    FatArrow,       // =>
    DoubleColon,    // ::
    Dot,            // .
    DotDot,         // ..
    At,             // @
    
    Superscript2,   // ²
    Superscript3,   // ³
    
    // Délimiteurs
    LParen,         // (
    RParen,         // )
    LBrace,         // {
    RBrace,         // }
    LBracket,       // [
    RBracket,       // ]
    Semicolon,      // ;
    Colon,          // :
    Comma,          // ,
    
    // Attributs
    Attribute(String),  // @identifier
    
    // Directives de programme
    ProgramAttr(String), // #![attr]
    
    // Spéciaux
    Ampersand,      // &
    Pipe,           // |
    Caret,          // ^
    Tilde,          // ~
    Question,       // ?
    Hash,           // #
    Dollar,         // $
    Bang,           // !
    
    // Fin de fichier
    Eof,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TokenType::Identifier(s) => write!(f, "identifier '{}'", s),
            TokenType::IntegerLiteral(s) => write!(f, "integer '{}'", s),
            TokenType::FloatLiteral(s) => write!(f, "float '{}'", s),
            TokenType::StringLiteral(s) => write!(f, "string \"{}\"", s),
            TokenType::Attribute(s) => write!(f, "@{}", s),
            TokenType::ProgramAttr(s) => write!(f, "#![{}]", s),
            _ => write!(f, "{:?}", self),
        }
    }
}

/// Token avec position
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub token_type: TokenType,
    pub span: Span,
    pub lexeme: String,
}

impl Token {
    pub fn new(token_type: TokenType, span: Span, lexeme: String) -> Self {
        Token {
            token_type,
            span,
            lexeme,
        }
    }
}

/// Erreurs lexicales
#[derive(Debug, Clone)]
pub struct LexerError {
    pub message: String,
    pub position: Position,
}

impl fmt::Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Lexer error at line {}, column {}: {}",
            self.position.line, self.position.column, self.message
        )
    }
}

/// Lexer principal
pub struct Lexer {
    input: Vec<char>,
    position: usize,
    current_pos: Position,
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            position: 0,
            current_pos: Position::new(),
            tokens: Vec::new(),
        }
    }

    /// Lance l'analyse lexicale
    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexerError> {
        while !self.is_at_end() {
            self.skip_whitespace_and_comments()?;
            
            if self.is_at_end() {
                break;
            }

            let start_pos = self.current_pos;
            let token = self.scan_token()?;
            
            if let Some(tok) = token {
                self.tokens.push(tok);
            }
        }

        // Ajouter le token EOF
        let eof_pos = self.current_pos;
        self.tokens.push(Token::new(
            TokenType::Eof,
            Span { start: eof_pos, end: eof_pos },
            String::new(),
        ));

        Ok(self.tokens.clone())
    }

    /// Scan un seul token
    fn scan_token(&mut self) -> Result<Option<Token>, LexerError> {
        let start_pos = self.current_pos;
        let ch = self.advance();

        let token_type = match ch {
            // Opérateurs simples
            '+' => {
                if self.match_char('=') {
                    TokenType::PlusAssign
                } else {
                    TokenType::Plus
                }
            }
            '-' => {
                if self.match_char('>') {
                    TokenType::Arrow
                } else if self.match_char('=') {
                    TokenType::MinusAssign
                } else {
                    TokenType::Minus
                }
            }
            '*' => {
                if self.match_char('=') {
                    TokenType::StarAssign
                } else {
                    TokenType::Star
                }
            }
            '/' => {
                if self.match_char('=') {
                    TokenType::SlashAssign
                } else {
                    TokenType::Slash
                }
            }
            '%' => TokenType::Percent,
            
            // Comparaisons
            '=' => {
                if self.match_char('=') {
                    TokenType::Eq
                } else if self.match_char('>') {
                    TokenType::FatArrow
                } else {
                    TokenType::Assign
                }
            }
            '!' => {
                if self.match_char('=') {
                    TokenType::Ne
                } else {
                    TokenType::Not
                }
            }
            '<' => {
                if self.match_char('=') {
                    TokenType::Le
                } else {
                    TokenType::Lt
                }
            }
            '>' => {
                if self.match_char('=') {
                    TokenType::Ge
                } else {
                    TokenType::Gt
                }
            }
            
            // Logiques
            '&' => {
                if self.match_char('&') {
                    TokenType::And
                } else {
                    TokenType::Ampersand
                }
            }
            '|' => {
                if self.match_char('|') {
                    TokenType::Or
                } else {
                    TokenType::Pipe
                }
            }
            
            // Délimiteurs
            '(' => TokenType::LParen,
            ')' => TokenType::RParen,
            '{' => TokenType::LBrace,
            '}' => TokenType::RBrace,
            '[' => TokenType::LBracket,
            ']' => TokenType::RBracket,
            ';' => TokenType::Semicolon,
            ',' => TokenType::Comma,
            
            // Colon et double colon
            ':' => {
                if self.match_char(':') {
                    TokenType::DoubleColon
                } else {
                    TokenType::Colon
                }
            }
            
            // Dot et range
            '.' => {
                if self.match_char('.') {
                    TokenType::DotDot
                } else if self.peek().is_ascii_digit() {
                    // C'est un float commençant par .
                    return self.scan_float_starting_with_dot(start_pos);
                } else {
                    TokenType::Dot
                }
            }
            
            // Attribut
            '@' => {
                return self.scan_attribute(start_pos);
            }
            
            // Programme attribute
            '#' => {
                if self.match_char('!') && self.match_char('[') {
                    return self.scan_program_attribute(start_pos);
                } else {
                    TokenType::Hash
                }
            }
            
            // Caractères spéciaux
            '^' => TokenType::Caret,
            '~' => TokenType::Tilde,
            '?' => TokenType::Question,
            '$' => TokenType::Dollar,
            
            // Superscripts
            '²' => TokenType::Superscript2,
            '³' => TokenType::Superscript3,
            
            // String literals
            '"' => {
                return self.scan_string(start_pos);
            }
            
            // Nombres
            '0'..='9' => {
                return self.scan_number(start_pos);
            }
            
            // Identifiants et mots-clés
            'a'..='z' | 'A'..='Z' | '_' => {
                return self.scan_identifier_or_keyword(start_pos);
            }
            
            _ => {
                return Err(LexerError {
                    message: format!("Unexpected character: '{}'", ch),
                    position: start_pos,
                });
            }
        };

        let end_pos = self.current_pos;
        let lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
        
        Ok(Some(Token::new(
            token_type,
            Span { start: start_pos, end: end_pos },
            lexeme,
        )))
    }

    /// Scan un identifiant ou mot-clé
    fn scan_identifier_or_keyword(&mut self, start_pos: Position) -> Result<Option<Token>, LexerError> {
        while self.peek().is_alphanumeric() || self.peek() == '_' {
            self.advance();
        }

        let end_pos = self.current_pos;
        let lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);

        let token_type = match lexeme.as_str() {
            // Mots-clés
            "fn" => TokenType::Fn,
            "let" => TokenType::Let,
            "mut" => TokenType::Mut,
            "const" => TokenType::Const,
            "type" => TokenType::Type,
            "struct" => TokenType::Struct,
            "trait" => TokenType::Trait,
            "impl" => TokenType::Impl,
            "for" => TokenType::For,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "match" => TokenType::Match,
            "loop" => TokenType::Loop,
            "while" => TokenType::While,
            "in" => TokenType::In,
            "parallel" => TokenType::Parallel,
            "return" => TokenType::Return,
            "use" => TokenType::Use,
            "unsafe" => TokenType::Unsafe,
            "asm" => TokenType::Asm,
            "as" => TokenType::As,
            "void" => TokenType::Void,
            
            // Types primitifs
            "u8" => TokenType::U8,
            "u16" => TokenType::U16,
            "u32" => TokenType::U32,
            "u64" => TokenType::U64,
            "u128" => TokenType::U128,
            "usize" => TokenType::USize,
            "i8" => TokenType::I8,
            "i16" => TokenType::I16,
            "i32" => TokenType::I32,
            "i64" => TokenType::I64,
            "i128" => TokenType::I128,
            "isize" => TokenType::ISize,
            "f32" => TokenType::F32,
            "f64" => TokenType::F64,
            "str" => TokenType::Str,
            "bool" => TokenType::Bool,
            
            // Unités scientifiques
            "meter" => TokenType::Meter,
            "second" => TokenType::Second,
            "kilogram" => TokenType::Kilogram,
            "newton" => TokenType::Newton,
            "joule" => TokenType::Joule,
            "pascal" => TokenType::Pascal,
            "hertz" => TokenType::Hertz,
            "ampere" => TokenType::Ampere,
            "kelvin" => TokenType::Kelvin,
            "mole" => TokenType::Mole,
            "candela" => TokenType::Candela,
            "hamiltonian" => TokenType::Hamiltonian,
            "complex" => TokenType::Complex,
            
            // Types spéciaux
            "vec3" => TokenType::Vec3,
            "WaveFunction" => TokenType::WaveFunction,
            "Tensor" => TokenType::Tensor,
            "Matrix" => TokenType::Matrix,
            "PhantomData" => TokenType::PhantomData,
            
            // Result/Option
            "Ok" => TokenType::Ok,
            "Err" => TokenType::Err,
            
            // Sinon c'est un identifiant
            _ => TokenType::Identifier(lexeme.clone()),
        };

        Ok(Some(Token::new(
            token_type,
            Span { start: start_pos, end: end_pos },
            lexeme,
        )))
    }

    /// Scan un nombre (entier ou flottant)
    fn scan_number(&mut self, start_pos: Position) -> Result<Option<Token>, LexerError> {
        // Regarder le premier caractère déjà consommé
        let first_char = self.input[start_pos.offset];
        
        // Gérer les nombres hexadécimaux
        if first_char == '0' && self.peek() == 'x' {
            self.advance(); // consommer 'x'
            return self.scan_hex_number(start_pos);
        }
        
        // Nombre décimal standard
        while self.peek().is_ascii_digit() {
            self.advance();
        }
        
        // Vérifier si c'est un flottant
        if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            self.advance(); // consommer '.'
            while self.peek().is_ascii_digit() {
                self.advance();
            }
            
            // Notation scientifique
            if self.peek() == 'e' || self.peek() == 'E' {
                self.advance();
                if self.peek() == '+' || self.peek() == '-' {
                    self.advance();
                }
                if !self.peek().is_ascii_digit() {
                    return Err(LexerError {
                        message: "Invalid scientific notation".to_string(),
                        position: self.current_pos,
                    });
                }
                while self.peek().is_ascii_digit() {
                    self.advance();
                }
            }
            
            let end_pos = self.current_pos;
            let lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
            
            return Ok(Some(Token::new(
                TokenType::FloatLiteral(lexeme.clone()),
                Span { start: start_pos, end: end_pos },
                lexeme,
            )));
        }
        
        // Notation scientifique pour entiers
        if self.peek() == 'e' || self.peek() == 'E' {
            self.advance();
            if self.peek() == '+' || self.peek() == '-' {
                self.advance();
            }
            if !self.peek().is_ascii_digit() {
                return Err(LexerError {
                    message: "Invalid scientific notation".to_string(),
                    position: self.current_pos,
                });
            }
            while self.peek().is_ascii_digit() {
                self.advance();
            }
            
            let end_pos = self.current_pos;
            let lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
            
            return Ok(Some(Token::new(
                TokenType::FloatLiteral(lexeme.clone()),
                Span { start: start_pos, end: end_pos },
                lexeme,
            )));
        }
        
        let end_pos = self.current_pos;
        let lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
        
        Ok(Some(Token::new(
            TokenType::IntegerLiteral(lexeme.clone()),
            Span { start: start_pos, end: end_pos },
            lexeme,
        )))
    }

    /// Scan un nombre hexadécimal
    fn scan_hex_number(&mut self, start_pos: Position) -> Result<Option<Token>, LexerError> {
        if !self.peek().is_ascii_hexdigit() {
            return Err(LexerError {
                message: "Invalid hexadecimal number".to_string(),
                position: self.current_pos,
            });
        }
        
        while self.peek().is_ascii_hexdigit() {
            self.advance();
        }
        
        let end_pos = self.current_pos;
        let lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
        
        Ok(Some(Token::new(
            TokenType::IntegerLiteral(lexeme.clone()),
            Span { start: start_pos, end: end_pos },
            lexeme,
        )))
    }

    /// Scan un float commençant par un point
    fn scan_float_starting_with_dot(&mut self, start_pos: Position) -> Result<Option<Token>, LexerError> {
        while self.peek().is_ascii_digit() {
            self.advance();
        }
        
        let end_pos = self.current_pos;
        let lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
        
        Ok(Some(Token::new(
            TokenType::FloatLiteral(lexeme.clone()),
            Span { start: start_pos, end: end_pos },
            lexeme,
        )))
    }

    /// Scan une string literal
    fn scan_string(&mut self, start_pos: Position) -> Result<Option<Token>, LexerError> {
        let mut value = String::new();
        
        while !self.is_at_end() && self.peek() != '"' {
            if self.peek() == '\n' {
                return Err(LexerError {
                    message: "Unterminated string literal".to_string(),
                    position: self.current_pos,
                });
            }
            
            if self.peek() == '\\' {
                self.advance();
                let escaped = match self.peek() {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    '\\' => '\\',
                    '"' => '"',
                    '\'' => '\'',
                    '0' => '\0',
                    _ => {
                        return Err(LexerError {
                            message: format!("Invalid escape sequence: \\{}", self.peek()),
                            position: self.current_pos,
                        });
                    }
                };
                value.push(escaped);
                self.advance();
            } else {
                value.push(self.advance());
            }
        }
        
        if self.is_at_end() {
            return Err(LexerError {
                message: "Unterminated string literal".to_string(),
                position: self.current_pos,
            });
        }
        
        self.advance(); // consommer le '"' final
        
        let end_pos = self.current_pos;
        let lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
        
        Ok(Some(Token::new(
            TokenType::StringLiteral(value),
            Span { start: start_pos, end: end_pos },
            lexeme,
        )))
    }

    /// Scan un attribut
    fn scan_attribute(&mut self, start_pos: Position) -> Result<Option<Token>, LexerError> {
        if !self.peek().is_alphabetic() && self.peek() != '_' {
            return Err(LexerError {
                message: "Expected attribute name after @".to_string(),
                position: self.current_pos,
            });
        }
        
        while self.peek().is_alphanumeric() || self.peek() == '_' {
            self.advance();
        }
        
        let end_pos = self.current_pos;
        let full_lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
        let attr_name = full_lexeme[1..].to_string(); // enlever le @
        
        Ok(Some(Token::new(
            TokenType::Attribute(attr_name),
            Span { start: start_pos, end: end_pos },
            full_lexeme,
        )))
    }

    /// Scan une directive de programme
    fn scan_program_attribute(&mut self, start_pos: Position) -> Result<Option<Token>, LexerError> {
        while !self.is_at_end() && self.peek() != ']' {
            self.advance();
        }
        
        if self.is_at_end() {
            return Err(LexerError {
                message: "Unterminated program attribute".to_string(),
                position: self.current_pos,
            });
        }
        
        self.advance(); // consommer ']'
        
        let end_pos = self.current_pos;
        let full_lexeme = self.get_lexeme(start_pos.offset, end_pos.offset);
        let attr_content = full_lexeme[3..full_lexeme.len()-1].to_string(); // enlever #![ et ]
        
        Ok(Some(Token::new(
            TokenType::ProgramAttr(attr_content),
            Span { start: start_pos, end: end_pos },
            full_lexeme,
        )))
    }

    /// Ignorer les espaces blancs et commentaires
    fn skip_whitespace_and_comments(&mut self) -> Result<(), LexerError> {
        loop {
            match self.peek() {
                ' ' | '\t' | '\r' => {
                    self.advance();
                }
                '\n' => {
                    self.advance();
                }
                '/' => {
                    if self.peek_next() == '/' {
                        // Commentaire de ligne
                        while !self.is_at_end() && self.peek() != '\n' {
                            self.advance();
                        }
                    } else if self.peek_next() == '*' {
                        // Commentaire de bloc
                        self.advance(); // /
                        self.advance(); // *
                        
                        let mut depth = 1;
                        while !self.is_at_end() && depth > 0 {
                            if self.peek() == '/' && self.peek_next() == '*' {
                                depth += 1;
                                self.advance();
                                self.advance();
                            } else if self.peek() == '*' && self.peek_next() == '/' {
                                depth -= 1;
                                self.advance();
                                self.advance();
                            } else {
                                self.advance();
                            }
                        }
                        
                        if depth > 0 {
                            return Err(LexerError {
                                message: "Unterminated block comment".to_string(),
                                position: self.current_pos,
                            });
                        }
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        Ok(())
    }

    /// Utilitaires
    fn advance(&mut self) -> char {
        let ch = self.input[self.position];
        self.position += 1;
        
        if ch == '\n' {
            self.current_pos.line += 1;
            self.current_pos.column = 1;
        } else {
            self.current_pos.column += 1;
        }
        self.current_pos.offset += 1;
        
        ch
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.input[self.position]
        }
    }

    fn peek_next(&self) -> char {
        if self.position + 1 >= self.input.len() {
            '\0'
        } else {
            self.input[self.position + 1]
        }
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() || self.peek() != expected {
            false
        } else {
            self.advance();
            true
        }
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.input.len()
    }

    fn get_lexeme(&self, start: usize, end: usize) -> String {
        self.input[start..end].iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keywords() {
        let mut lexer = Lexer::new("fn let mut struct");
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0].token_type, TokenType::Fn);
        assert_eq!(tokens[1].token_type, TokenType::Let);
        assert_eq!(tokens[2].token_type, TokenType::Mut);
        assert_eq!(tokens[3].token_type, TokenType::Struct);
    }

    #[test]
    fn test_identifiers() {
        let mut lexer = Lexer::new("my_var _test var123");
        let tokens = lexer.tokenize().unwrap();
        
        assert!(matches!(tokens[0].token_type, TokenType::Identifier(_)));
        assert!(matches!(tokens[1].token_type, TokenType::Identifier(_)));
        assert!(matches!(tokens[2].token_type, TokenType::Identifier(_)));
    }

    #[test]
    fn test_numbers() {
        let mut lexer = Lexer::new("42 3.14 0x1A 5.972e24");
        let tokens = lexer.tokenize().unwrap();
        
        assert!(matches!(tokens[0].token_type, TokenType::IntegerLiteral(_)));
        assert!(matches!(tokens[1].token_type, TokenType::FloatLiteral(_)));
        assert!(matches!(tokens[2].token_type, TokenType::IntegerLiteral(_)));
        assert!(matches!(tokens[3].token_type, TokenType::FloatLiteral(_)));
    }

    #[test]
    fn test_strings() {
        let mut lexer = Lexer::new(r#""hello world" "test\n""#);
        let tokens = lexer.tokenize().unwrap();
        
        assert!(matches!(tokens[0].token_type, TokenType::StringLiteral(_)));
        assert!(matches!(tokens[1].token_type, TokenType::StringLiteral(_)));
    }

    #[test]
    fn test_operators() {
        let mut lexer = Lexer::new("+ - * / == != <= >= -> =>");
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0].token_type, TokenType::Plus);
        assert_eq!(tokens[1].token_type, TokenType::Minus);
        assert_eq!(tokens[2].token_type, TokenType::Star);
        assert_eq!(tokens[3].token_type, TokenType::Slash);
        assert_eq!(tokens[4].token_type, TokenType::Eq);
        assert_eq!(tokens[5].token_type, TokenType::Ne);
        assert_eq!(tokens[6].token_type, TokenType::Le);
        assert_eq!(tokens[7].token_type, TokenType::Ge);
        assert_eq!(tokens[8].token_type, TokenType::Arrow);
        assert_eq!(tokens[9].token_type, TokenType::FatArrow);
    }

    #[test]
    fn test_attributes() {
        let mut lexer = Lexer::new("@inline @kernel");
        let tokens = lexer.tokenize().unwrap();
        
        assert!(matches!(tokens[0].token_type, TokenType::Attribute(_)));
        assert!(matches!(tokens[1].token_type, TokenType::Attribute(_)));
    }

    #[test]
    fn test_program_attributes() {
        let mut lexer = Lexer::new("#![no_std] #![kernel]");
        let tokens = lexer.tokenize().unwrap();
        
        assert!(matches!(tokens[0].token_type, TokenType::ProgramAttr(_)));
        assert!(matches!(tokens[1].token_type, TokenType::ProgramAttr(_)));
    }

    #[test]
    fn test_scientific_units() {
        let mut lexer = Lexer::new("meter kilogram newton joule");
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0].token_type, TokenType::Meter);
        assert_eq!(tokens[1].token_type, TokenType::Kilogram);
        assert_eq!(tokens[2].token_type, TokenType::Newton);
        assert_eq!(tokens[3].token_type, TokenType::Joule);
    }

    #[test]
    fn test_comments() {
        let mut lexer = Lexer::new("let x = 5; // this is a comment\nlet y = 10;");
        let tokens = lexer.tokenize().unwrap();
        
        // Les commentaires doivent être ignorés
        assert_eq!(tokens.len(), 9); // let x = 5 ; let y = 10 ; EOF
    }

    #[test]
    fn test_complete_function() {
        let code = r#"
            @inline
            fn add(a: u32, b: u32) -> u32 {
                return a + b;
            }
        "#;
        
        let mut lexer = Lexer::new(code);
        let result = lexer.tokenize();
        
        assert!(result.is_ok());
    }
}
