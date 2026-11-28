//! A batch directory:
//!
//! ```text
//! <batch>/manifest.json        how the batch was made, and how far it got
//! <batch>/index.jsonl          one IndexEntry per finished run, in completion order
//! <batch>/runs/<id>.json.gz    one RunDoc per run
//! ```
//!
//! A single writer thread owns the files; workers send finished runs over a channel. A run's
//! document is written to a temporary name and renamed, and its index line is appended (and
//! flushed) after that, so a reader of a batch still being written only ever sees complete runs.

use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::thread::JoinHandle;

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;

use crate::schema::{IndexEntry, Manifest, RunDoc};

pub fn run_file(run_id: u64) -> String {
    format!("runs/{run_id:06}.json.gz")
}

pub fn write_manifest(dir: &Path, m: &Manifest) -> std::io::Result<()> {
    let tmp = dir.join("manifest.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(m)?)?;
    std::fs::rename(tmp, dir.join("manifest.json"))
}

pub fn read_manifest(dir: &Path) -> std::io::Result<Manifest> {
    Ok(serde_json::from_slice(&std::fs::read(dir.join("manifest.json"))?)?)
}

/// `doc` as gzipped JSON.
pub fn gzip_doc(doc: &RunDoc) -> std::io::Result<Vec<u8>> {
    let mut gz = GzEncoder::new(Vec::new(), Compression::new(6));
    serde_json::to_writer(&mut gz, doc)?;
    gz.finish()
}

/// Writes `bytes` to `path` through a temporary file, so readers never see half a file.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)
}

/// Writes `doc` as gzipped JSON to `path`.
pub fn write_doc(path: &Path, doc: &RunDoc) -> std::io::Result<()> {
    write_atomic(path, &gzip_doc(doc)?)
}

/// A run ready to be written: compressing happens on the worker that played it.
pub struct Encoded {
    entry: IndexEntry,
    bytes: Vec<u8>,
}

impl Encoded {
    pub fn new(doc: RunDoc) -> std::io::Result<Encoded> {
        let bytes = gzip_doc(&doc)?;
        let file = run_file(doc.header.run_id);
        Ok(Encoded { entry: IndexEntry { header: doc.header, summary: doc.summary, file }, bytes })
    }
}

pub fn read_doc(path: &Path) -> std::io::Result<RunDoc> {
    let mut s = String::new();
    GzDecoder::new(File::open(path)?).read_to_string(&mut s)?;
    Ok(serde_json::from_str(&s)?)
}

pub fn read_index(dir: &Path) -> std::io::Result<Vec<IndexEntry>> {
    let s = std::fs::read_to_string(dir.join("index.jsonl"))?;
    s.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).map_err(Into::into)).collect()
}

pub struct BatchWriter {
    tx: Option<Sender<Encoded>>,
    handle: Option<JoinHandle<std::io::Result<u64>>>,
    dir: PathBuf,
}

impl BatchWriter {
    /// Creates `dir` (which must not exist unless `force`) and writes the manifest.
    pub fn create(dir: &Path, manifest: &Manifest, force: bool) -> std::io::Result<BatchWriter> {
        if dir.exists() {
            if !force {
                return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, format!("{} exists (use --force to overwrite)", dir.display())));
            }
            std::fs::remove_dir_all(dir)?;
        }
        std::fs::create_dir_all(dir.join("runs"))?;
        write_manifest(dir, manifest)?;
        let mut index = BufWriter::new(File::create(dir.join("index.jsonl"))?);
        let (tx, rx) = channel::<Encoded>();
        let root = dir.to_path_buf();
        let handle = std::thread::spawn(move || -> std::io::Result<u64> {
            let mut n = 0u64;
            for Encoded { entry, bytes } in rx {
                write_atomic(&root.join(&entry.file), &bytes)?;
                serde_json::to_writer(&mut index, &entry)?;
                index.write_all(b"\n")?;
                index.flush()?;
                n += 1;
            }
            Ok(n)
        });
        Ok(BatchWriter { tx: Some(tx), handle: Some(handle), dir: dir.to_path_buf() })
    }

    pub fn sender(&self) -> Sender<Encoded> {
        self.tx.clone().expect("writer closed")
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Waits for every queued run to be written; returns how many were.
    pub fn finish(mut self) -> std::io::Result<u64> {
        drop(self.tx.take());
        self.handle.take().expect("joined twice").join().expect("writer thread panicked")
    }
}
