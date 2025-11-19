// linker.rs - Linker pour A.S.T.R.A.L

use std::path::{Path, PathBuf};
use std::process::Command;
use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct LinkerError {
    pub message: String,
}

impl fmt::Display for LinkerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Linker error: {}", self.message)
    }
}

impl Error for LinkerError {}

/// Configuration du linker
pub struct LinkerConfig {
    pub output_path: PathBuf,
    pub object_files: Vec<PathBuf>,
    pub library_paths: Vec<PathBuf>,
    pub libraries: Vec<String>,
    pub is_static: bool,
    pub is_no_std: bool,
    pub target_triple: String,
    pub optimization_level: OptimizationLevel,
}

#[derive(Debug, Clone, Copy)]
pub enum OptimizationLevel {
    O0,  // Pas d'optimisation
    O1,  // Optimisation basique
    O2,  // Optimisation standard
    O3,  // Optimisation aggressive
    Os,  // Optimisation pour la taille
}

impl OptimizationLevel {
    pub fn as_str(&self) -> &str {
        match self {
            OptimizationLevel::O0 => "-O0",
            OptimizationLevel::O1 => "-O1",
            OptimizationLevel::O2 => "-O2",
            OptimizationLevel::O3 => "-O3",
            OptimizationLevel::Os => "-Os",
        }
    }
}

impl Default for LinkerConfig {
    fn default() -> Self {
        LinkerConfig {
            output_path: PathBuf::from("a.out"),
            object_files: Vec::new(),
            library_paths: Vec::new(),
            libraries: Vec::new(),
            is_static: false,
            is_no_std: false,
            target_triple: "x86_64-unknown-linux-gnu".to_string(),
            optimization_level: OptimizationLevel::O2,
        }
    }
}

/// Linker pour A.S.T.R.A.L
pub struct Linker {
    config: LinkerConfig,
}

impl Linker {
    pub fn new(config: LinkerConfig) -> Self {
        Linker { config }
    }

    /// Créer un exécutable
    pub fn link(&self) -> Result<(), Box<dyn Error>> {
        if self.config.is_no_std {
            self.link_no_std()
        } else {
            self.link_with_std()
        }
    }

    /// Linker avec la bibliothèque standard
    fn link_with_std(&self) -> Result<(), Box<dyn Error>> {
        let mut cmd = if self.config.target_triple.contains("linux") {
            Command::new("gcc")
        } else if self.config.target_triple.contains("darwin") {
            Command::new("clang")
        } else {
            Command::new("gcc")
        };

        // Ajouter les fichiers objets
        for obj in &self.config.object_files {
            cmd.arg(obj);
        }

        // Ajouter les chemins de bibliothèques
        for lib_path in &self.config.library_paths {
            cmd.arg("-L").arg(lib_path);
        }

        // Ajouter les bibliothèques
        for lib in &self.config.libraries {
            cmd.arg("-l").arg(lib);
        }

        // Optimisation
        cmd.arg(self.config.optimization_level.as_str());

        // Fichier de sortie
        cmd.arg("-o").arg(&self.config.output_path);

        // Static linking si demandé
        if self.config.is_static {
            cmd.arg("-static");
        }

        // Exécuter le linker
        let output = cmd.output()?;

        if !output.status.success() {
            return Err(Box::new(LinkerError {
                message: String::from_utf8_lossy(&output.stderr).to_string(),
            }));
        }

        Ok(())
    }

    /// Linker sans la bibliothèque standard (pour OS/kernel)
    fn link_no_std(&self) -> Result<(), Box<dyn Error>> {
        let mut cmd = Command::new("ld");

        // Ajouter les fichiers objets
        for obj in &self.config.object_files {
            cmd.arg(obj);
        }

        // Script de linker pour kernel
        cmd.arg("-T").arg("kernel.ld");

        // Pas de bibliothèque standard
        cmd.arg("-nostdlib");

        // Fichier de sortie
        cmd.arg("-o").arg(&self.config.output_path);

        // Exécuter le linker
        let output = cmd.output()?;

        if !output.status.success() {
            return Err(Box::new(LinkerError {
                message: String::from_utf8_lossy(&output.stderr).to_string(),
            }));
        }

        Ok(())
    }

    /// Créer une bibliothèque statique
    pub fn create_static_library(&self, lib_name: &str) -> Result<(), Box<dyn Error>> {
        let mut cmd = Command::new("ar");

        cmd.arg("rcs");
        cmd.arg(format!("lib{}.a", lib_name));

        for obj in &self.config.object_files {
            cmd.arg(obj);
        }

        let output = cmd.output()?;

        if !output.status.success() {
            return Err(Box::new(LinkerError {
                message: String::from_utf8_lossy(&output.stderr).to_string(),
            }));
        }

        Ok(())
    }

    /// Créer une bibliothèque dynamique
    pub fn create_shared_library(&self, lib_name: &str) -> Result<(), Box<dyn Error>> {
        let mut cmd = Command::new("gcc");

        cmd.arg("-shared");
        cmd.arg("-fPIC");

        for obj in &self.config.object_files {
            cmd.arg(obj);
        }

        cmd.arg("-o").arg(format!("lib{}.so", lib_name));

        let output = cmd.output()?;

        if !output.status.success() {
            return Err(Box::new(LinkerError {
                message: String::from_utf8_lossy(&output.stderr).to_string(),
            }));
        }

        Ok(())
    }
}

/// Script de linker pour kernel (kernel.ld)
pub fn generate_kernel_linker_script(output_path: &Path) -> Result<(), Box<dyn Error>> {
    use std::fs::File;
    use std::io::Write;

    let script = r#"
ENTRY(_start)

SECTIONS
{
    . = 0x100000;

    .boot :
    {
        *(.boot)
    }

    .text :
    {
        *(.text)
    }

    .rodata :
    {
        *(.rodata)
    }

    .data :
    {
        *(.data)
    }

    .bss :
    {
        *(COMMON)
        *(.bss)
    }
}
"#;

    let mut file = File::create(output_path)?;
    file.write_all(script.as_bytes())?;

    Ok(())
}
