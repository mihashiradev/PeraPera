// Replays edits printed in PERAPERA_WAV mode and shows what the text field would contain.
// node scripts/replay.mjs typed.log ["expected text"]
import { readFileSync } from 'node:fs';

const [file, expected] = process.argv.slice(2);
let field = [];
for (const line of readFileSync(file, 'utf8').split(/\r?\n/)) {
  const edit = line.match(/^-(\d+) \+(".*")$/);
  if (!edit) continue;
  field.splice(field.length - Number(edit[1]));
  field.push(...JSON.parse(edit[2]));
  console.log(field.join(''));
}
if (expected && !field.join('').toLowerCase().includes(expected.toLowerCase())) {
  console.error(`Expected text not found: ${expected}`);
  process.exit(1);
}
