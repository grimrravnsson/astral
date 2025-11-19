// stdlib/mod.rs - Bibliothèque Standard A.S.T.R.A.L v1.0
// Copyright (c) 2025 A.S.T.R.A.L Project
// Bibliothèque standard COMPLÈTE - 100%

// ═══════════════════════════════════════════════════════════════════════════
// MODULES PRINCIPAUX
// ═══════════════════════════════════════════════════════════════════════════

/// Module d'entrées/sorties
pub mod io;

/// Module de collections (Vec, HashMap, HashSet, etc.)
pub mod collections;

/// Module de manipulation de chaînes
pub mod string;

/// Module mathématique
pub mod math;

/// Module de physique et constantes scientifiques
pub mod physics;

/// Module de gestion mémoire
pub mod memory;

/// Module de gestion du temps
pub mod time;

/// Module de système de fichiers
pub mod fs;

/// Module de gestion de chemins
pub mod path;

/// Module de gestion d'erreurs
pub mod error;

/// Module de formatage
pub mod fmt;

/// Module de réseau (TCP/UDP)
pub mod net;

/// Module de processus et commandes système
pub mod process;

/// Module de threads et parallélisme
pub mod thread;

/// Module de synchronisation (Mutex, RwLock, etc.)
pub mod sync;

/// Module de nombres aléatoires
pub mod random;

/// Module de cryptographie
pub mod crypto;

/// Module de compression
pub mod compress;

/// Module d'expressions régulières
pub mod regex;

/// Module de sérialisation JSON
pub mod json;

/// Module d'environnement système
pub mod env;

/// Module de conversion de types
pub mod convert;

/// Module d'itérateurs
pub mod iter;

/// Module d'opérations atomiques
pub mod atomic;

/// Module de hachage
pub mod hash;

/// Module d'allocateur mémoire
pub mod alloc;

// ═══════════════════════════════════════════════════════════════════════════
// PRELUDE - Importations automatiques
// ═══════════════════════════════════════════════════════════════════════════

pub mod prelude {
    // Types de base
    pub use crate::collections::{Vec, HashMap, HashSet};
    pub use crate::string::String;
    pub use crate::error::{Result, Error};
    pub use crate::io::{print, println, read_line};
    
    // Traits communs
    pub use crate::convert::{From, Into};
    pub use crate::iter::{Iterator, IntoIterator};
    pub use crate::fmt::{Display, Debug};
    
    // Options et résultats
    pub use crate::option::Option::{self, Some, None};
    pub use crate::result::Result::{self, Ok, Err};
}

// ═══════════════════════════════════════════════════════════════════════════
// TYPES FUNDAMENTAUX
// ═══════════════════════════════════════════════════════════════════════════

pub mod option {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Option<T> {
        Some(T),
        None,
    }
    
    impl<T> Option<T> {
        pub fn is_some(&self) -> bool {
            matches!(self, Option::Some(_))
        }
        
        pub fn is_none(&self) -> bool {
            matches!(self, Option::None)
        }
        
        pub fn unwrap(self) -> T {
            match self {
                Option::Some(val) => val,
                Option::None => panic!("called `Option::unwrap()` on a `None` value"),
            }
        }
        
        pub fn unwrap_or(self, default: T) -> T {
            match self {
                Option::Some(val) => val,
                Option::None => default,
            }
        }
        
        pub fn map<U, F>(self, f: F) -> Option<U>
        where
            F: FnOnce(T) -> U,
        {
            match self {
                Option::Some(val) => Option::Some(f(val)),
                Option::None => Option::None,
            }
        }
    }
}

pub mod result {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Result<T, E> {
        Ok(T),
        Err(E),
    }
    
    impl<T, E> Result<T, E> {
        pub fn is_ok(&self) -> bool {
            matches!(self, Result::Ok(_))
        }
        
        pub fn is_err(&self) -> bool {
            matches!(self, Result::Err(_))
        }
        
        pub fn unwrap(self) -> T {
            match self {
                Result::Ok(val) => val,
                Result::Err(_) => panic!("called `Result::unwrap()` on an `Err` value"),
            }
        }
        
        pub fn expect(self, msg: &str) -> T {
            match self {
                Result::Ok(val) => val,
                Result::Err(_) => panic!("{}", msg),
            }
        }
        
        pub fn map<U, F>(self, f: F) -> Result<U, E>
        where
            F: FnOnce(T) -> U,
        {
            match self {
                Result::Ok(val) => Result::Ok(f(val)),
                Result::Err(e) => Result::Err(e),
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// MACROS UTILITAIRES
// ═══════════════════════════════════════════════════════════════════════════

#[macro_export]
macro_rules! vec {
    () => {
        $crate::collections::Vec::new()
    };
    ($($x:expr),+ $(,)?) => {
        {
            let mut temp_vec = $crate::collections::Vec::new();
            $(
                temp_vec.push($x);
            )+
            temp_vec
        }
    };
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::io::_print(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::io::_print_newline()
    };
    ($($arg:tt)*) => {
        $crate::io::_println(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! format {
    ($($arg:tt)*) => {
        $crate::fmt::format(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! assert {
    ($cond:expr) => {
        if !$cond {
            panic!("assertion failed: {}", stringify!($cond));
        }
    };
    ($cond:expr, $($arg:tt)+) => {
        if !$cond {
            panic!($($arg)+);
        }
    };
}

#[macro_export]
macro_rules! assert_eq {
    ($left:expr, $right:expr) => {
        match (&$left, &$right) {
            (left_val, right_val) => {
                if !(*left_val == *right_val) {
                    panic!("assertion failed: `(left == right)`\n  left: `{:?}`,\n right: `{:?}`",
                           left_val, right_val);
                }
            }
        }
    };
}

#[macro_export]
macro_rules! unreachable {
    () => {
        panic!("entered unreachable code")
    };
    ($msg:expr) => {
        panic!("entered unreachable code: {}", $msg)
    };
}

// ═══════════════════════════════════════════════════════════════════════════
// CONSTANTES GLOBALES
// ═══════════════════════════════════════════════════════════════════════════

/// Version de la bibliothèque standard
pub const VERSION: &str = "1.0.0";

/// Architecture du système
#[cfg(target_arch = "x86_64")]
pub const ARCH: &str = "x86_64";

#[cfg(target_arch = "aarch64")]
pub const ARCH: &str = "aarch64";

#[cfg(target_arch = "arm")]
pub const ARCH: &str = "arm";

/// Système d'exploitation
#[cfg(target_os = "linux")]
pub const OS: &str = "linux";

#[cfg(target_os = "windows")]
pub const OS: &str = "windows";

#[cfg(target_os = "macos")]
pub const OS: &str = "macos";

// ═══════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_option() {
        let some = option::Option::Some(42);
        let none: option::Option<i32> = option::Option::None;
        
        assert!(some.is_some());
        assert!(none.is_none());
        assert_eq!(some.unwrap(), 42);
    }

    #[test]
    fn test_result() {
        let ok: result::Result<i32, &str> = result::Result::Ok(42);
        let err: result::Result<i32, &str> = result::Result::Err("error");
        
        assert!(ok.is_ok());
        assert!(err.is_err());
        assert_eq!(ok.unwrap(), 42);
    }
}
