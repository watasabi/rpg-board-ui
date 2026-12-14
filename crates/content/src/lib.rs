//! `rpg_content` — carrega o `Compendium` (definido em `rpg_rules::content`,
//! struct pura de dados) a partir de JSON embutido no binário ou de um
//! diretório (usado pelos testes e pelo `content-tool`).

use std::path::Path;
use std::sync::LazyLock;

use include_dir::{Dir, include_dir};
use rpg_rules::content::Compendium;
use sha2::{Digest, Sha256};

static EMBEDDED_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../content");

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("falha ao ler '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("falha ao decodificar '{path}': {source}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("arquivo ausente: '{0}'")]
    Missing(String),
}

static EMBEDDED: LazyLock<Compendium> = LazyLock::new(|| {
    load_from_embedded_dir(&EMBEDDED_DIR).unwrap_or_else(|e| {
        panic!("falha ao carregar o compêndio embutido: {e}");
    })
});

/// Compêndio embutido no binário (via `include_dir!`), carregado uma única vez.
pub fn embedded() -> &'static Compendium {
    &EMBEDDED
}

/// Carrega o compêndio a partir de um diretório no disco (testes, `content-tool`).
pub fn from_dir(path: &Path) -> Result<Compendium, LoadError> {
    let read = |name: &str| -> Result<String, LoadError> {
        std::fs::read_to_string(path.join(name)).map_err(|e| LoadError::Io {
            path: name.to_string(),
            source: e,
        })
    };
    let parse = |name: &str, s: &str| -> Result<serde_json::Value, LoadError> {
        serde_json::from_str(s).map_err(|e| LoadError::Json {
            path: name.to_string(),
            source: e,
        })
    };

    let mut comp = Compendium::default();
    load_map(&mut comp.conditions, path, "conditions.json")?;
    load_map(&mut comp.glossary, path, "glossary.json")?;
    load_map(&mut comp.languages, path, "languages.json")?;
    load_map(&mut comp.species, path, "species.json")?;
    load_map(&mut comp.backgrounds, path, "backgrounds.json")?;
    load_map(&mut comp.feats, path, "feats.json")?;
    load_map(&mut comp.spells, path, "spells.json")?;
    load_map(&mut comp.items, path, "items.json")?;
    load_map(&mut comp.creatures, path, "creatures.json")?;

    let tables_path = path.join("tables.json");
    if tables_path.exists() {
        let s = read("tables.json")?;
        let v = parse("tables.json", &s)?;
        comp.tables = Some(serde_json::from_value(v).map_err(|e| LoadError::Json {
            path: "tables.json".to_string(),
            source: e,
        })?);
    }

    let classes_dir = path.join("classes");
    if classes_dir.exists() {
        for entry in std::fs::read_dir(&classes_dir).map_err(|e| LoadError::Io {
            path: "classes/".to_string(),
            source: e,
        })? {
            let entry = entry.map_err(|e| LoadError::Io {
                path: "classes/".to_string(),
                source: e,
            })?;
            let file_path = entry.path();
            if file_path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let name = file_path.file_name().unwrap().to_string_lossy().to_string();
            let s = std::fs::read_to_string(&file_path).map_err(|e| LoadError::Io {
                path: name.clone(),
                source: e,
            })?;
            let class: rpg_rules::content::ClassDef =
                serde_json::from_str(&s).map_err(|e| LoadError::Json {
                    path: name.clone(),
                    source: e,
                })?;
            comp.classes.insert(class.id.clone(), class);
        }
    }

    Ok(comp)
}

fn load_map<T: serde::de::DeserializeOwned + HasId>(
    map: &mut std::collections::BTreeMap<String, T>,
    base: &Path,
    file: &str,
) -> Result<(), LoadError> {
    let full = base.join(file);
    if !full.exists() {
        return Ok(());
    }
    let s = std::fs::read_to_string(&full).map_err(|e| LoadError::Io {
        path: file.to_string(),
        source: e,
    })?;
    let items: Vec<T> = serde_json::from_str(&s).map_err(|e| LoadError::Json {
        path: file.to_string(),
        source: e,
    })?;
    for item in items {
        map.insert(item.id().to_string(), item);
    }
    Ok(())
}

trait HasId {
    fn id(&self) -> &str;
}
macro_rules! impl_has_id {
    ($t:ty) => {
        impl HasId for $t {
            fn id(&self) -> &str {
                &self.id
            }
        }
    };
}
impl_has_id!(rpg_rules::content::ConditionDef);
impl_has_id!(rpg_rules::content::GlossaryEntry);
impl_has_id!(rpg_rules::content::LanguageDef);
impl_has_id!(rpg_rules::content::SpeciesDef);
impl_has_id!(rpg_rules::content::BackgroundDef);
impl_has_id!(rpg_rules::content::FeatDef);
impl_has_id!(rpg_rules::content::SpellDef);
impl_has_id!(rpg_rules::content::ItemDef);
impl_has_id!(rpg_rules::content::CreatureDef);

fn load_from_embedded_dir(dir: &Dir<'_>) -> Result<Compendium, Box<dyn std::error::Error>> {
    // Em produção o conteúdo embutido é lido diretamente dos bytes do `include_dir!`;
    // reaproveitamos o parser baseado em arquivo escrevendo-o num diretório temporário
    // seria caro em runtime, então percorremos a árvore em memória diretamente.
    let mut comp = Compendium::default();
    load_embedded_map(dir, &mut comp.conditions, "conditions.json")?;
    load_embedded_map(dir, &mut comp.glossary, "glossary.json")?;
    load_embedded_map(dir, &mut comp.languages, "languages.json")?;
    load_embedded_map(dir, &mut comp.species, "species.json")?;
    load_embedded_map(dir, &mut comp.backgrounds, "backgrounds.json")?;
    load_embedded_map(dir, &mut comp.feats, "feats.json")?;
    load_embedded_map(dir, &mut comp.spells, "spells.json")?;
    load_embedded_map(dir, &mut comp.items, "items.json")?;
    load_embedded_map(dir, &mut comp.creatures, "creatures.json")?;
    if let Some(f) = dir.get_file("tables.json") {
        comp.tables = Some(serde_json::from_slice(f.contents())?);
    }
    if let Some(classes_dir) = dir.get_dir("classes") {
        for file in classes_dir.files() {
            let class: rpg_rules::content::ClassDef = serde_json::from_slice(file.contents())?;
            comp.classes.insert(class.id.clone(), class);
        }
    }
    Ok(comp)
}

fn load_embedded_map<T: serde::de::DeserializeOwned + HasId>(
    dir: &Dir<'_>,
    map: &mut std::collections::BTreeMap<String, T>,
    file: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(f) = dir.get_file(file) {
        let items: Vec<T> = serde_json::from_slice(f.contents())?;
        for item in items {
            map.insert(item.id().to_string(), item);
        }
    }
    Ok(())
}

fn hash_dir(dir: &Dir<'_>, hasher: &mut Sha256) {
    for entry in dir.entries() {
        match entry {
            include_dir::DirEntry::File(f) => {
                hasher.update(f.path().to_string_lossy().as_bytes());
                hasher.update(f.contents());
            }
            include_dir::DirEntry::Dir(d) => hash_dir(d, hasher),
        }
    }
}

/// sha256 dos bytes do conteúdo embutido, usado como `ETag`.
pub fn content_hash() -> String {
    let mut hasher = Sha256::new();
    hash_dir(&EMBEDDED_DIR, &mut hasher);
    format!("{:x}", hasher.finalize())
}
