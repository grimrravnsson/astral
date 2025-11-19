// stdlib/io.rs - Module I/O Complet
// Gestion complète des entrées/sorties

use crate::error::{Error, Result};
use crate::fs::File;
use std::io::{self, Write, Read, BufRead, BufReader, BufWriter};

// ═══════════════════════════════════════════════════════════════════════════
// FONCTIONS DE BASE
// ═══════════════════════════════════════════════════════════════════════════

/// Affiche une chaîne sans saut de ligne
pub fn print(s: &str) {
    let _ = io::stdout().write_all(s.as_bytes());
    let _ = io::stdout().flush();
}

/// Affiche une chaîne avec saut de ligne
pub fn println(s: &str) {
    let _ = writeln!(io::stdout(), "{}", s);
    let _ = io::stdout().flush();
}

/// Affiche sur stderr
pub fn eprint(s: &str) {
    let _ = io::stderr().write_all(s.as_bytes());
    let _ = io::stderr().flush();
}

/// Affiche sur stderr avec saut de ligne
pub fn eprintln(s: &str) {
    let _ = writeln!(io::stderr(), "{}", s);
    let _ = io::stderr().flush();
}

/// Lit une ligne depuis stdin
pub fn read_line() -> Result<String> {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| Error::IoError(e.to_string()))?;
    Ok(input.trim().to_string())
}

/// Lit tout stdin
pub fn read_all() -> Result<String> {
    let mut buffer = String::new();
    io::stdin()
        .read_to_string(&mut buffer)
        .map_err(|e| Error::IoError(e.to_string()))?;
    Ok(buffer)
}

/// Lit stdin en bytes
pub fn read_bytes() -> Result<Vec<u8>> {
    let mut buffer = Vec::new();
    io::stdin()
        .read_to_end(&mut buffer)
        .map_err(|e| Error::IoError(e.to_string()))?;
    Ok(buffer)
}

// ═══════════════════════════════════════════════════════════════════════════
// STRUCTURES PRINCIPALES
// ═══════════════════════════════════════════════════════════════════════════

/// Stdin - Entrée standard
pub struct Stdin {
    inner: io::Stdin,
}

impl Stdin {
    pub fn new() -> Self {
        Stdin {
            inner: io::stdin(),
        }
    }

    pub fn read_line(&mut self) -> Result<String> {
        let mut buffer = String::new();
        self.inner
            .read_line(&mut buffer)
            .map_err(|e| Error::IoError(e.to_string()))?;
        Ok(buffer.trim().to_string())
    }

    pub fn read_all(&mut self) -> Result<String> {
        let mut buffer = String::new();
        self.inner
            .read_to_string(&mut buffer)
            .map_err(|e| Error::IoError(e.to_string()))?;
        Ok(buffer)
    }

    pub fn lines(&self) -> Lines {
        Lines {
            reader: BufReader::new(io::stdin()),
        }
    }
}

/// Stdout - Sortie standard
pub struct Stdout {
    inner: io::Stdout,
}

impl Stdout {
    pub fn new() -> Self {
        Stdout {
            inner: io::stdout(),
        }
    }

    pub fn write(&mut self, data: &[u8]) -> Result<usize> {
        self.inner
            .write(data)
            .map_err(|e| Error::IoError(e.to_string()))
    }

    pub fn write_str(&mut self, s: &str) -> Result<()> {
        self.inner
            .write_all(s.as_bytes())
            .map_err(|e| Error::IoError(e.to_string()))
    }

    pub fn flush(&mut self) -> Result<()> {
        self.inner
            .flush()
            .map_err(|e| Error::IoError(e.to_string()))
    }
}

/// Stderr - Sortie d'erreur
pub struct Stderr {
    inner: io::Stderr,
}

impl Stderr {
    pub fn new() -> Self {
        Stderr {
            inner: io::stderr(),
        }
    }

    pub fn write(&mut self, data: &[u8]) -> Result<usize> {
        self.inner
            .write(data)
            .map_err(|e| Error::IoError(e.to_string()))
    }

    pub fn write_str(&mut self, s: &str) -> Result<()> {
        self.inner
            .write_all(s.as_bytes())
            .map_err(|e| Error::IoError(e.to_string()))
    }

    pub fn flush(&mut self) -> Result<()> {
        self.inner
            .flush()
            .map_err(|e| Error::IoError(e.to_string()))
    }
}

/// Itérateur de lignes
pub struct Lines {
    reader: BufReader<io::Stdin>,
}

impl Iterator for Lines {
    type Item = Result<String>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) => None,
            Ok(_) => Some(Ok(line.trim().to_string())),
            Err(e) => Some(Err(Error::IoError(e.to_string()))),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// READERS ET WRITERS
// ═══════════════════════════════════════════════════════════════════════════

/// Reader générique
pub trait Reader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize>;
    fn read_to_string(&mut self, buf: &mut String) -> Result<usize>;
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize>;
}

/// Writer générique
pub trait Writer {
    fn write(&mut self, buf: &[u8]) -> Result<usize>;
    fn write_all(&mut self, buf: &[u8]) -> Result<()>;
    fn flush(&mut self) -> Result<()>;
}

/// BufReader - Lecture bufférisée
pub struct BufferedReader<R> {
    inner: BufReader<R>,
}

impl<R: Read> BufferedReader<R> {
    pub fn new(reader: R) -> Self {
        BufferedReader {
            inner: BufReader::new(reader),
        }
    }

    pub fn with_capacity(capacity: usize, reader: R) -> Self {
        BufferedReader {
            inner: BufReader::with_capacity(capacity, reader),
        }
    }

    pub fn read_line(&mut self) -> Result<String> {
        let mut line = String::new();
        self.inner
            .read_line(&mut line)
            .map_err(|e| Error::IoError(e.to_string()))?;
        Ok(line)
    }

    pub fn lines(&mut self) -> impl Iterator<Item = Result<String>> + '_ {
        self.inner.lines().map(|line| {
            line.map_err(|e| Error::IoError(e.to_string()))
        })
    }
}

/// BufWriter - Écriture bufférisée
pub struct BufferedWriter<W> {
    inner: BufWriter<W>,
}

impl<W: Write> BufferedWriter<W> {
    pub fn new(writer: W) -> Self {
        BufferedWriter {
            inner: BufWriter::new(writer),
        }
    }

    pub fn with_capacity(capacity: usize, writer: W) -> Self {
        BufferedWriter {
            inner: BufWriter::with_capacity(capacity, writer),
        }
    }

    pub fn write(&mut self, buf: &[u8]) -> Result<usize> {
        self.inner
            .write(buf)
            .map_err(|e| Error::IoError(e.to_string()))
    }

    pub fn flush(&mut self) -> Result<()> {
        self.inner
            .flush()
            .map_err(|e| Error::IoError(e.to_string()))
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// CURSORS (Lecture/Écriture en mémoire)
// ═══════════════════════════════════════════════════════════════════════════

/// Cursor - Lecture/écriture en mémoire
pub struct Cursor<T> {
    inner: io::Cursor<T>,
}

impl Cursor<Vec<u8>> {
    pub fn new(data: Vec<u8>) -> Self {
        Cursor {
            inner: io::Cursor::new(data),
        }
    }

    pub fn position(&self) -> u64 {
        self.inner.position()
    }

    pub fn set_position(&mut self, pos: u64) {
        self.inner.set_position(pos);
    }

    pub fn into_inner(self) -> Vec<u8> {
        self.inner.into_inner()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// FONCTIONS UTILITAIRES
// ═══════════════════════════════════════════════════════════════════════════

/// Copie des données d'un reader vers un writer
pub fn copy<R: Read, W: Write>(reader: &mut R, writer: &mut W) -> Result<u64> {
    io::copy(reader, writer).map_err(|e| Error::IoError(e.to_string()))
}

/// Vide un reader
pub fn sink() -> Sink {
    Sink
}

/// Sink - Writer qui ignore tout
pub struct Sink;

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Empty - Reader qui ne contient rien
pub struct Empty;

impl Read for Empty {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }
}

pub fn empty() -> Empty {
    Empty
}

/// Repeat - Reader qui répète un byte
pub struct Repeat {
    byte: u8,
}

pub fn repeat(byte: u8) -> Repeat {
    Repeat { byte }
}

impl Read for Repeat {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        for b in buf {
            *b = self.byte;
        }
        Ok(buf.len())
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor() {
        let mut cursor = Cursor::new(vec![1, 2, 3, 4, 5]);
        assert_eq!(cursor.position(), 0);
        cursor.set_position(2);
        assert_eq!(cursor.position(), 2);
    }

    #[test]
    fn test_empty() {
        let mut empty = empty();
        let mut buf = [0u8; 10];
        assert_eq!(empty.read(&mut buf).unwrap(), 0);
    }

    #[test]
    fn test_repeat() {
        let mut repeat = repeat(42);
        let mut buf = [0u8; 10];
        repeat.read(&mut buf).unwrap();
        assert_eq!(buf, [42; 10]);
    }
}
