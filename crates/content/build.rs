//! `include_dir!` (usado em `src/lib.rs` para embutir `content/` no binário) não
//! registra sozinho uma dependência de rebuild sobre os arquivos do diretório:
//! sem este script, `cargo build`/`cargo test` podem reutilizar um artefato em
//! cache e servir conteúdo desatualizado mesmo depois de editar `content/*.json`.
//! Aqui avisamos o cargo para recompilar sempre que qualquer arquivo sob
//! `content/` mudar.
use std::path::Path;

fn watch_dir(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            watch_dir(&path);
        } else {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR definido");
    let content_dir = Path::new(&manifest_dir).join("../../content");
    watch_dir(&content_dir);
}
