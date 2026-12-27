//! TinyASR models: one ships with the installer, the rest are downloaded from the TinyASR repository.

use flate2::read::GzDecoder;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::{fs, io};
use tauri::{path::BaseDirectory, AppHandle, Manager};

/// Same commit as the library in Cargo.toml: the model format is tied to its version.
const SOURCE: &str = "https://raw.githubusercontent.com/dkaraush/tinyasr/39021c5372df3d311c9968583c60331e03ab097b/models";
pub const BUNDLED: &str = "en-ru-uk";

pub struct Pack {
    pub id: &'static str,
    pub langs: &'static [&'static str],
    /// Archive size in bytes.
    size: u64,
    sha256: &'static str,
}

#[rustfmt::skip]
pub const PACKS: &[Pack] = &[
    Pack { id: "en-ru-uk", langs: &["ru", "en", "uk"], size: 33400935, sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53" },
    Pack { id: "en-es-it-pt", langs: &["es", "it", "pt"], size: 32201841, sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20" },
    Pack { id: "fr-de", langs: &["fr", "de"], size: 32274593, sha256: "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226" },
    Pack { id: "pl-cs-sk", langs: &["pl", "cs", "sk"], size: 31813790, sha256: "571550b959e5214de3d8426db75cf108eda63bb532795200c32f0838fbb91849" },
    Pack { id: "tr-az", langs: &["tr", "az"], size: 31313514, sha256: "84120b4649fa4d0d44888ef149d03cac9e4cdfd895d3dd17739f07cc63c85f67" },
    Pack { id: "kk-ky", langs: &["kk", "ky"], size: 37766871, sha256: "8cebf29c2f128fbbeed46a93681f47303dc80d0418a723671ba56fe2c2da1f06" },
    Pack { id: "zh", langs: &["zh-Hans"], size: 37248441, sha256: "5c381dab6ed388ac485c957835e3fe0d67edaebf00c98163b0666dabab478eea" },
    Pack { id: "ja", langs: &["ja"], size: 38764152, sha256: "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7" },
];

#[derive(Serialize)]
pub struct Status {
    id: &'static str,
    langs: &'static [&'static str],
    size: u64,
    bundled: bool,
    ready: bool,
}

pub fn find(id: &str) -> Result<&'static Pack, String> {
    PACKS
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| format!("unknown model {id}"))
}

/// A file from the installer.
pub fn resource(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    app.path()
        .resolve(format!("models/{name}"), BaseDirectory::Resource)
        .map_err(|e| e.to_string())
}

pub fn path(app: &AppHandle, pack: &Pack) -> Result<PathBuf, String> {
    let name = format!("{}.tzf", pack.id);
    if pack.id == BUNDLED {
        return resource(app, &name);
    }
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    Ok(dir.join("models").join(name))
}

pub fn ready(app: &AppHandle) -> impl Iterator<Item = &'static Pack> + '_ {
    PACKS
        .iter()
        .filter(|p| path(app, p).is_ok_and(|f| f.is_file()))
}

pub fn status(app: &AppHandle) -> Vec<Status> {
    PACKS
        .iter()
        .map(|p| Status {
            id: p.id,
            langs: p.langs,
            size: p.size,
            bundled: p.id == BUNDLED,
            ready: path(app, p).is_ok_and(|f| f.is_file()),
        })
        .collect()
}

pub fn delete(app: &AppHandle, id: &str) -> Result<(), String> {
    let pack = find(id)?;
    if pack.id == BUNDLED {
        return Err("the built-in model cannot be deleted".into());
    }
    fs::remove_file(path(app, pack)?).map_err(|e| e.to_string())
}

/// `progress` receives the downloaded fraction, 0..1.
pub fn download(app: &AppHandle, id: &str, progress: impl FnMut(f64)) -> Result<(), String> {
    let pack = find(id)?;
    let target = path(app, pack)?;
    let response = ureq::get(format!("{SOURCE}/{}.tzf.gz", pack.id))
        .call()
        .map_err(|e| e.to_string())?;
    unpack(response.into_body().into_reader(), pack, &target, progress)
}

/// Unpacks on the fly and puts the file in place only if the checksum matches.
fn unpack(
    source: impl io::Read,
    pack: &Pack,
    target: &Path,
    progress: impl FnMut(f64),
) -> Result<(), String> {
    let part = target.with_extension("part");
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut tee = Tee {
        source: source.take(pack.size + 1),
        hash: Sha256::new(),
        read: 0,
        size: pack.size,
        progress,
    };
    let result = (|| {
        let mut file = fs::File::create(&part)?;
        io::copy(&mut GzDecoder::new(&mut tee), &mut file)?;
        io::copy(&mut tee, &mut io::sink())?;
        file.sync_all()
    })()
    .map_err(|e: io::Error| e.to_string())
    .and_then(|()| {
        let hash: String = tee
            .hash
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if hash != pack.sha256 {
            return Err("checksum mismatch".into());
        }
        fs::rename(&part, target).map_err(|e| e.to_string())
    });
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

/// Hashes and reports progress while passing data through.
struct Tee<R, F> {
    source: R,
    hash: Sha256,
    read: u64,
    size: u64,
    progress: F,
}

impl<R: io::Read, F: FnMut(f64)> io::Read for Tee<R, F> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.source.read(buf)?;
        self.hash.update(&buf[..n]);
        self.read += n as u64;
        (self.progress)(self.read as f64 / self.size as f64);
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn keeps_only_files_with_the_right_checksum() {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(b"model").unwrap();
        let gz = gz.finish().unwrap();
        let sum: String = Sha256::digest(&gz)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let good = Pack {
            id: "x",
            langs: &[],
            size: gz.len() as u64,
            sha256: Box::leak(sum.into_boxed_str()),
        };
        let dir = std::env::temp_dir().join(format!("perapera-models-{}", std::process::id()));
        let target = dir.join("x.tzf");

        let bad = Pack {
            sha256: "00",
            ..Pack { ..good }
        };
        assert!(unpack(&gz[..], &bad, &target, |_| {}).is_err());
        assert!(!target.exists() && !target.with_extension("part").exists());

        assert!(unpack(&gz[..gz.len() / 2], &bad, &target, |_| {}).is_err());
        assert!(!target.exists());

        let mut last = 0.0;
        let good = Pack {
            sha256: Box::leak(
                Sha256::digest(&gz)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
                    .into_boxed_str(),
            ),
            ..bad
        };
        unpack(&gz[..], &good, &target, |p| last = p).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"model");
        assert_eq!(last, 1.0);
        fs::remove_dir_all(dir).unwrap();
    }
}
