use burn_store::{
    BurnpackStore,
    ModuleSnapshot
};

use crate::engine_structs::EngineStructs;

use std::path::PathBuf;

/// Все места, где ищем файл весов, в порядке приоритета.
fn weights_candidates(size: usize) -> Vec<PathBuf> {
    let file = format!("net_{}x{}.bpk", size, size);
    let mut dirs: Vec<PathBuf> = Vec::new();

    // 1. Явно заданная папка (переменная окружения или аргумент --weights-dir)
    if let Ok(d) = std::env::var("GO_WEIGHTS_DIR") {
        dirs.push(PathBuf::from(d));
    }

    // 2. Рядом с exe и выше (target/release -> корень проекта)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.join("weights"));
            dirs.push(dir.to_path_buf());
            if let Some(root) = dir.parent().and_then(|p| p.parent()) {
                dirs.push(root.join("weights"));
            }
        }
    }

    // 3. Путь на момент компиляции и текущая папка
    dirs.push(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../weights")));
    dirs.push(PathBuf::from("weights"));

    dirs.into_iter().map(|d| d.join(&file)).collect()
}

/// Сигнатура прежняя, чтобы не ломать вызовы в других файлах.
pub fn weights_path(size: usize) -> Option<PathBuf> {
    weights_candidates(size).into_iter().find(|p| p.exists())
}

//Saves the weights for current net
pub fn save_weight(obj: &mut EngineStructs) {
    eprintln!("Save");

    let path = format!("weights/net_{}x{}.bpk", obj.size, obj.size);
    std::fs::create_dir_all("weights").expect("failed to create weights dir");
    let _ = std::fs::remove_file(&path);

    let mut store = BurnpackStore::from_file(path);
    obj.net
        .clone()
        .save_into(&mut store)
        .expect("failed to save weights");
}

//Loads the weights from bpk
pub fn load_weight(obj: &mut EngineStructs) -> Result<(), String> {
    let path = weights_path(obj.size).ok_or_else(|| {
        let tried = weights_candidates(obj.size)
            .iter()
            .map(|p| format!("  {}", p.display()))
            .collect::<Vec<_>>()
            .join("\n");
        format!("no weights file for {0}x{0}, tried:\n{1}", obj.size, tried)
    })?;

    let mut store = BurnpackStore::from_file(path.clone());
    let result = obj
        .net
        .load_from(&mut store)
        .map_err(|e| format!("failed to load {}: {e}", path.display()))?;

    if !result.is_success() {
        return Err(format!("weights applied with problems: {result:?}"));
    }

    // ВАЖНО: stderr, а не stdout, иначе ломается GTP
    eprintln!("loaded weights: {}", path.display());
    Ok(())
}