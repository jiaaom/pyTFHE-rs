use crate::error::MapError;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs;
use std::fs::File;
use std::io::{Read, Write};

pub fn read_compressed(fname: String) -> Result<Vec<u8>, std::io::Error> {
    let mut file = File::open(fname)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    let mut d = GzDecoder::new(&buffer[..]);
    let mut decompressed = Vec::new();
    d.read_to_end(&mut decompressed)?;
    Ok(decompressed)
}

pub fn write_compressed(fname: String, data: Vec<u8>) -> Result<(), std::io::Error> {
    let mut e = GzEncoder::new(Vec::new(), Compression::default());
    let bin_raw: &[u8] = &data;
    e.write_all(bin_raw)?;
    let compressed = e.finish()?;
    fs::write(fname, compressed)?;
    Ok(())
}
