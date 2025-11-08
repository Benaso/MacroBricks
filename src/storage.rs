use crate::types::MouseEventRecord;
use serde_json;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

pub fn save_records<P: AsRef<Path>>(path: P, records: &Vec<MouseEventRecord>) -> anyhow::Result<()> {
    let f = File::create(path)?;
    let w = BufWriter::new(f);
    serde_json::to_writer_pretty(w, records)?;
    Ok(())
}

pub fn load_records<P: AsRef<Path>>(path: P) -> anyhow::Result<Vec<MouseEventRecord>> {
    let f = File::open(path)?;
    let r = BufReader::new(f);
    let records = serde_json::from_reader(r)?;
    Ok(records)
}