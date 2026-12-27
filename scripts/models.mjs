// Downloads the built-in TinyASR models into src-tauri/models. Runs by itself before a build.
// Same commit as the tinyasr dependency in src-tauri/Cargo.toml: the model format is tied to its version.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const SOURCE = 'https://raw.githubusercontent.com/dkaraush/tinyasr/39021c5372df3d311c9968583c60331e03ab097b/models';
const FILES = {
  'en-ru-uk.tzf': '78ab8bfdf294829dcc804ec9403283bb9ce4e69483ea59812c49ea5934b7ee69',
  'silero_vad.onnx': 'f6f4407b41e05e277e7f5cfd9b9ae957b1dfe763c6076a934734c0b448e09b31',
  'tinylid.bin': 'fd4535843d26625a3267b5ca269e145007c62188da718672930bb409653e64bc',
};
const dir = new URL('../src-tauri/models/', import.meta.url);
const sha256 = (data) => createHash('sha256').update(data).digest('hex');

mkdirSync(dir, { recursive: true });
await Promise.all(
  Object.entries(FILES).map(async ([name, hash]) => {
    const file = new URL(name, dir);
    if (existsSync(file) && sha256(readFileSync(file)) === hash) return;
    console.log(`Downloading ${name}…`);
    const response = await fetch(`${SOURCE}/${name}.gz`);
    if (!response.ok) throw new Error(`${name}: HTTP ${response.status}`);
    const data = gunzipSync(Buffer.from(await response.arrayBuffer()));
    if (sha256(data) !== hash) throw new Error(`${name}: checksum mismatch`);
    writeFileSync(file, data);
  }),
);
