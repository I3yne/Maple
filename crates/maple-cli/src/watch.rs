//! `maple watch` — rebuild on file changes (adapted from Mint's watch.rs, kept as-is).
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    time::Duration,
};

use maple_core::codegen::BuildTarget;
use maple_core::config::Config;
use maple_core::paths::canonical;
use crate::build::run as build_once;

struct Paths {
    source: PathBuf,
    project: PathBuf,
    config: PathBuf,
}

fn watch_paths(root: &Path) -> Paths {
    let config = Config::load(root)
        .map(|(config, _)| config)
        .unwrap_or_default();
    let source = root.join(config.src);
    let project = root.join(config.project);
    Paths {
        source: canonical(&source).unwrap_or(source),
        project: canonical(&project).unwrap_or(project),
        config: root.join("maple.config"),
    }
}

fn root_for(config: &Path) -> &Path {
    config.parent().expect("config parent")
}

fn relevant(event: &Event, paths: &Paths) -> bool {
    if matches!(event.kind, EventKind::Access(_)) {
        return false;
    }
    event.paths.iter().any(|path| {
        path.starts_with(&paths.source)
            || path.starts_with(&paths.project)
            || (paths.source.starts_with(path) && path != root_for(&paths.config))
            || path == &paths.config
    })
}

fn subscribe(
    root: &Path,
    paths: &Paths,
    tx: mpsc::Sender<notify::Result<Event>>,
) -> Result<RecommendedWatcher, String> {
    let mut watcher = notify::recommended_watcher(move |event| {
        let _ = tx.send(event);
    })
    .map_err(|e| format!("cannot create watcher: {e}"))?;
    watcher
        .watch(root, RecursiveMode::NonRecursive)
        .map_err(|e| format!("cannot watch {}: {e}", root.display()))?;
    let source_watch = paths.source.ancestors().find(|path| path.is_dir());
    if let Some(source_watch) = source_watch {
        // A missing nested source is observed through its nearest existing parent.
        if source_watch != root || paths.source != root {
            watcher
                .watch(source_watch, RecursiveMode::Recursive)
                .map_err(|e| format!("cannot watch {}: {e}", source_watch.display()))?;
        }
    }
    Ok(watcher)
}

pub fn run(
    root: &Path,
    target: BuildTarget,
) -> Result<(), String> {
    let root = canonical(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let (tx, rx) = mpsc::channel();
    let mut paths = watch_paths(&root);
    let mut watcher = subscribe(&root, &paths, tx.clone())?;
    println!(
        "Watching {} (Ctrl-C to stop).",
        maple_core::paths::display_path(&root)
    );
    // Initial build
    let input = if root.extension().is_some_and(|e| e == "mple") {
        root.clone()
    } else {
        root.join("src/main.mple")
    };
    if input.is_file() {
        if let Err(e) = build_once(&input, &root.join("out"), target, None) {
            eprintln!("{e}");
        }
    }
    loop {
        let event = rx.recv().map_err(|e| format!("watcher stopped: {e}"))?;
        let mut rebuild = match event {
            Ok(event) => relevant(&event, &paths),
            Err(e) => {
                eprintln!("watch error: {e}");
                false
            }
        };
        loop {
            match rx.recv_timeout(Duration::from_millis(150)) {
                Ok(Ok(event)) => rebuild |= relevant(&event, &paths),
                Ok(Err(e)) => eprintln!("watch error: {e}"),
                Err(mpsc::RecvTimeoutError::Timeout) => break,
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err("watcher stopped".into()),
            }
        }
        if rebuild {
            let new_paths = watch_paths(&root);
            // Subscribe before dropping the old watcher to avoid missing changes.
            match subscribe(&root, &new_paths, tx.clone()) {
                Ok(new_watcher) => {
                    watcher = new_watcher;
                    paths = new_paths;
                }
                Err(e) => eprintln!("watch configuration: {e}"),
            }
            // Initial build: input is <root>/src/main.mple (or whatever the config says)
            // For now use the root as input if it's a .mple file, else look for src/main.mple
            let input = if root.extension().is_some_and(|e| e == "mple") {
                root.clone()
            } else {
                root.join("src/main.mple")
            };
            if input.is_file() {
                if let Err(e) = build_once(&input, &root.join("out"), target, None) {
                    eprintln!("{e}");
                }
            }
        }
        // Retain the active watcher for the lifetime of the loop.
        let _ = &watcher;
    }
}