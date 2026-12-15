import { mkdir, writeFile } from 'node:fs/promises';
import { deflateSync } from 'node:zlib';
import { fileURLToPath } from 'node:url';

const directory = fileURLToPath(new URL('./out/', import.meta.url));
await mkdir(directory, { recursive: true });

function crc32(data) {
  let crc = 0xffffffff;
  for (const byte of data) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1));
  }
  return (crc ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const name = Buffer.from(type);
  const length = Buffer.alloc(4); length.writeUInt32BE(data.length);
  const checksum = Buffer.alloc(4); checksum.writeUInt32BE(crc32(Buffer.concat([name, data])));
  return Buffer.concat([length, name, data, checksum]);
}
const width = 480, height = 300;
for (let index = 0; index < 12; index++) {
  const raw = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const p = y * (width * 4 + 1) + 1 + x * 4;
      const panel = x > 42 && x < 438 && y > 42 && y < 258;
      const bar = panel && y > 190 - ((Math.floor(x / 40) * 37 + index * 13) % 100) && x % 40 < 22;
      raw[p] = bar ? 240 : panel ? 220 : (65 + index * 9 + x / 12) % 256;
      raw[p + 1] = bar ? 180 : panel ? 225 : (55 + y / 5 + index * 4) % 256;
      raw[p + 2] = bar ? 110 : panel ? 250 : (155 + x / 9) % 256;
      raw[p + 3] = 255;
    }
  }
  const header = Buffer.alloc(13); header.writeUInt32BE(width, 0); header.writeUInt32BE(height, 4); header[8] = 8; header[9] = 6;
  const png = Buffer.concat([Buffer.from('89504e470d0a1a0a', 'hex'), chunk('IHDR', header), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]);
  await writeFile(new URL(`./out/demo-${String(index + 1).padStart(2, '0')}.png`, import.meta.url), png);
}
console.log('Generated 12 fictional PNGs in scripts/demo/out/.');
