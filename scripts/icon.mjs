// Makes every icon size from the two drawings in src-tauri/icons. Run it with `pnpm icon`.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { inflateSync } from "node:zlib";

const icons = "src-tauri/icons";
const large = readFileSync(join(icons, "icon.svg"), "utf8");
const small = readFileSync(join(icons, "icon-small.svg"), "utf8");
const work = mkdtempSync(join(tmpdir(), "icon-"));
// What Windows asks for at every screen scale. The largest goes first, because the
// window and the taskbar can get the first one.
const windowsSizes = [256, 128, 96, 64, 48, 40, 32, 24, 20, 16];
const largestSmall = 32;

function make(svg, files, options = []) {
  const input = join(work, "icon.svg");
  writeFileSync(input, svg);
  const command = ["tauri", "icon", input, "--output", work, ...options];
  execFileSync("pnpm", command, { stdio: "inherit" });
  for (const file of files) copyFileSync(join(work, file), join(icons, file));
}

/** The pixels of a PNG with 8 bits for each of red, green, blue and alpha. */
function readPng(png) {
  const width = png.readUInt32BE(16);
  const height = png.readUInt32BE(20);
  if (png[24] !== 8 || png[25] !== 6) throw new Error("This PNG has another color format.");
  const parts = [];
  for (let at = 8; at < png.length; ) {
    const length = png.readUInt32BE(at);
    if (png.toString("latin1", at + 4, at + 8) === "IDAT") {
      parts.push(png.subarray(at + 8, at + 8 + length));
    }
    at += length + 12;
  }
  const lines = inflateSync(Buffer.concat(parts));
  const row = width * 4;
  const pixels = Buffer.alloc(row * height);
  for (let y = 0; y < height; y++) {
    const filter = lines[y * (row + 1)];
    for (let x = 0; x < row; x++) {
      const at = y * row + x;
      const left = x >= 4 ? pixels[at - 4] : 0;
      const up = y ? pixels[at - row] : 0;
      const corner = x >= 4 && y ? pixels[at - row - 4] : 0;
      const guess = left + up - corner;
      const [a, b, c] = [left, up, corner].map((value) => Math.abs(guess - value));
      const nearest = a <= b && a <= c ? left : b <= c ? up : corner;
      const added = [0, left, up, (left + up) >> 1, nearest][filter];
      pixels[at] = lines[y * (row + 1) + 1 + x] + added;
    }
  }
  return { width, height, pixels };
}

/** The old bitmap form, which every part of Windows can show. */
function bitmap(png) {
  const { width, height, pixels } = readPng(png);
  const header = Buffer.alloc(40);
  header.writeUInt32LE(40, 0);
  header.writeInt32LE(width, 4);
  header.writeInt32LE(height * 2, 8);
  header.writeUInt16LE(1, 12);
  header.writeUInt16LE(32, 14);
  const colors = Buffer.alloc(pixels.length);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const from = (y * width + x) * 4;
      const to = ((height - 1 - y) * width + x) * 4;
      const [red, green, blue, alpha] = pixels.subarray(from, from + 4);
      colors.set([blue, green, red, alpha], to);
    }
  }
  const mask = Buffer.alloc(Math.ceil(width / 32) * 4 * height);
  return Buffer.concat([header, colors, mask]);
}

function makeWindowsIcon() {
  const pictures = windowsSizes.map((size) => {
    const png = readFileSync(join(work, `${size}x${size}.png`));
    return { size, data: size === 256 ? png : bitmap(png) };
  });
  const directory = Buffer.alloc(6 + 16 * pictures.length);
  directory.writeUInt16LE(1, 2);
  directory.writeUInt16LE(pictures.length, 4);
  let offset = directory.length;
  pictures.forEach(({ size, data }, index) => {
    const at = 6 + 16 * index;
    // One byte is too small for 256, which is written as 0.
    directory[at] = directory[at + 1] = size % 256;
    directory.writeUInt16LE(1, at + 4);
    directory.writeUInt16LE(32, at + 6);
    directory.writeUInt32LE(data.length, at + 8);
    directory.writeUInt32LE(offset, at + 12);
    offset += data.length;
  });
  const icon = Buffer.concat([directory, ...pictures.map(({ data }) => data)]);
  writeFileSync(join(icons, "icon.ico"), icon);
}

try {
  make(large, ["128x128.png", "128x128@2x.png", "icon.png"]);
  make(small, ["32x32.png"]);
  // Mac icons keep a margin of 100 pixels around a tile of 824, or they look too large in the Dock.
  make(large.replace('viewBox="0 0 1024 1024"', 'viewBox="-124 -124 1272 1272"'), ["icon.icns"]);
  make(large, [], ["--png", windowsSizes.filter((size) => size > largestSmall).join(",")]);
  make(small, [], ["--png", windowsSizes.filter((size) => size <= largestSmall).join(",")]);
  makeWindowsIcon();
} finally {
  rmSync(work, { recursive: true });
}
