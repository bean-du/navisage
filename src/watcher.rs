//! File system watching for automatic re-indexing.
//!
//! This module provides the [`WatcherService`] for monitoring file system changes
//! and automatically re-indexing modified files. It uses the `notify` crate to watch
//! for file changes and triggers incremental re-indexing.
//!
//! # Overview
//!
//! The watcher runs asynchronously and responds to file system events:
//! - File creation - indexes new files
//! - File modification - re-indexes changed files
//! - File deletion - handled by incremental indexing cleanup
//!
//! # Examples
//!
//! ```no_run
//! use navisage::advanced::{WatcherService, Indexer, Storage};
//! use std::sync::Arc;
//! use std::path::Path;
//!
//! # async fn example() -> anyhow::Result<()> {
//! let indexer = Arc::new(Indexer::new());
//! let storage = Arc::new(Storage::new(Path::new("./db")).await?);
//! let watcher = WatcherService::new(indexer, storage);
//!
//! // Start watching (runs in background)
//! watcher.watch(Path::new("src")).await?;
//! # Ok(())
//! # }
//! ```

use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher, Event, EventKind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use crate::indexer::Indexer;
use crate::storage::Storage;
use std::sync::Arc;
use tokio::sync::mpsc;

/// File system watcher for automatic code re-indexing.
///
/// Monitors a directory tree for file changes and automatically re-indexes
/// modified or created files. Runs asynchronously in the background.
///
/// # Examples
///
/// ```no_run
/// use navisage::advanced::{WatcherService, Indexer, Storage};
/// use std::sync::Arc;
/// use std::path::Path;
///
/// # async fn example() -> anyhow::Result<()> {
/// let indexer = Arc::new(Indexer::new());
/// let storage = Arc::new(Storage::new(Path::new("./db")).await?);
/// let watcher = WatcherService::new(indexer, storage);
///
/// watcher.watch(Path::new("src")).await?;
/// # Ok(())
/// # }
/// ```
pub struct WatcherService {
    /// Code indexer
    indexer: Arc<Indexer>,
    /// Database storage
    storage: Arc<Storage>,
}

impl WatcherService {
    /// Create a new watcher service.
    ///
    /// # Arguments
    ///
    /// * `indexer` - Shared indexer instance
    /// * `storage` - Shared storage instance
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use navisage::advanced::{WatcherService, Indexer, Storage};
    /// use std::sync::Arc;
    /// use std::path::Path;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let indexer = Arc::new(Indexer::new());
    /// let storage = Arc::new(Storage::new(Path::new("./db")).await?);
    /// let watcher = WatcherService::new(indexer, storage);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(indexer: Arc<Indexer>, storage: Arc<Storage>) -> Self {
        Self { indexer, storage }
    }

    /// Start watching a directory for file changes.
    ///
    /// Sets up file system watching and spawns background tasks to handle events.
    /// This method returns immediately; watching continues in the background.
    ///
    /// # Arguments
    ///
    /// * `root` - Root directory to watch recursively
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the watcher was started successfully.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - File system watcher cannot be initialized
    /// - The specified directory doesn't exist
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use navisage::advanced::{WatcherService, Indexer, Storage};
    /// # use std::sync::Arc;
    /// # use std::path::Path;
    /// # async fn example() -> anyhow::Result<()> {
    /// # let indexer = Arc::new(Indexer::new());
    /// # let storage = Arc::new(Storage::new(Path::new("./db")).await?);
    /// let watcher = WatcherService::new(indexer, storage);
    /// watcher.watch(Path::new("src")).await?;
    /// println!("Watching directory...");
    /// # Ok(())
    /// # }
    /// ```
    pub async fn watch(&self, root: &Path) -> anyhow::Result<()> {
        // Create tokio channel for async event processing
        let (async_tx, mut async_rx) = mpsc::unbounded_channel::<PathBuf>();
        
        // Create sync channel for notify crate
        let (sync_tx, sync_rx) = channel();

        // Initialize file system watcher
        let mut watcher = RecommendedWatcher::new(sync_tx, Config::default())?;
        watcher.watch(root, RecursiveMode::Recursive)?;

        println!("Watching {}", root.display());

        // Clone Arc references for background tasks
        let indexer = self.indexer.clone();
        let storage = self.storage.clone();

        // Spawn blocking thread to receive sync events and forward to async channel
        tokio::task::spawn_blocking(move || {
            for res in sync_rx {
                match res {
                    Ok(event) => {
                        // Forward file change events to async channel
                        if should_process_event(&event) {
                            for path in event.paths {
                                if path.is_file() {
                                    let _ = async_tx.send(path);
                                }
                            }
                        }
                    },
                    Err(e) => eprintln!("watch error: {:?}", e),
                }
            }
            
            // Keep watcher alive
            drop(watcher);
        });

        // Spawn async task to process file change events
        let indexer_clone = indexer.clone();
        let storage_clone = storage.clone();
        
        tokio::spawn(async move {
            while let Some(path) = async_rx.recv().await {
                if let Err(e) = Self::process_file_change(&path, &indexer_clone, &storage_clone).await {
                    eprintln!("Error processing file change {:?}: {:?}", path, e);
                }
            }
        });

        Ok(())
    }

    /// Process a single file change event.
    ///
    /// Re-indexes the specified file when it's created or modified.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the changed file
    /// * `indexer` - Indexer instance
    /// * `storage` - Storage instance
    async fn process_file_change(path: &Path, indexer: &Indexer, storage: &Storage) -> anyhow::Result<()> {
        println!("Processing file change: {:?}", path);
        
        // Re-index just this file
        if let Ok(map) = indexer.process_file(path) {
            storage.save_map(map).await?;
            println!("Re-indexed: {:?}", path);
        }
        
        Ok(())
    }
}

/// Determine if a file system event should trigger re-indexing.
///
/// Returns `true` for file creation and modification events, `false` for others.
fn should_process_event(event: &Event) -> bool {
    matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Modify(_)
    )
}
