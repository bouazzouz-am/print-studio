#!/usr/bin/env node
// Enforce AC-2 / PRD 4.1: no floats in the pure domain crate (`core`).
//
// Scans Rust sources in `core/` (or paths passed as arguments) for `f32`/`f64`
// tokens and float literals. Comments and string/char literals are stripped
// before scanning so documentation may still mention floats. Exits 1 on any
// violation, 0 when clean.

import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const SCRIPT_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(SCRIPT_DIR, '..');

const SKIP_DIRS = new Set(['target', 'node_modules', '.git']);

// `f32` / `f64` used as an identifier or path segment (not as a numeric suffix).
const FLOAT_TYPE_PATTERN = /(?<![A-Za-z0-9_])f(?:32|64)(?![A-Za-z0-9_])/g;

// Decimal float literals: suffixed (`1f32`, `1.0f64`, `1e5f64`), with a
// fractional part (`1.5`, `1.5e-3`), exponent-only (`1e5`), or trailing-dot
// (`1.` not followed by `.` or an identifier start).
const FLOAT_LITERAL_PATTERN =
  /(?<![A-Za-z0-9_])(?:\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d[\d_]*)?f(?:32|64)|\d[\d_]*\.\d[\d_]*(?:[eE][+-]?\d[\d_]*)?|\d[\d_]*[eE][+-]?\d[\d_]*|\d[\d_]*\.(?![.\w]))/g;

/**
 * Replaces comments and string/char literals with spaces while preserving
 * newlines, so regex matches on the result map back to original positions.
 * Handles Rust line comments, nested block comments, raw strings, escaped
 * strings, and char literals (without confusing lifetimes).
 */
function stripCommentsAndStrings(source) {
  const out = source.split('');
  const length = source.length;
  let i = 0;

  const blank = (from, to) => {
    for (let k = from; k < to; k++) {
      if (out[k] !== '\n' && out[k] !== '\r') out[k] = ' ';
    }
  };

  while (i < length) {
    const char = source[i];
    const next = source[i + 1];

    // Line comment.
    if (char === '/' && next === '/') {
      const start = i;
      i += 2;
      while (i < length && source[i] !== '\n') i++;
      blank(start, i);
      continue;
    }

    // Nested block comment.
    if (char === '/' && next === '*') {
      const start = i;
      let depth = 1;
      i += 2;
      while (i < length && depth > 0) {
        if (source[i] === '/' && source[i + 1] === '*') {
          depth++;
          i += 2;
        } else if (source[i] === '*' && source[i + 1] === '/') {
          depth--;
          i += 2;
        } else {
          i++;
        }
      }
      blank(start, i);
      continue;
    }

    // Raw string: r"...", r#"..."#, br#"..."#, cr#"..."# (the r is reached
    // after any b/c prefix has been skipped as a plain identifier char).
    if (char === 'r' && (next === '"' || next === '#')) {
      let j = i + 1;
      let hashes = 0;
      while (source[j] === '#') {
        hashes++;
        j++;
      }
      if (source[j] === '"') {
        const start = i;
        j++;
        const closing = `"${'#'.repeat(hashes)}`;
        const end = source.indexOf(closing, j);
        i = end === -1 ? length : end + closing.length;
        blank(start, i);
        continue;
      }
    }

    // Normal / byte / C string literal.
    if (char === '"') {
      const start = i;
      i++;
      while (i < length) {
        if (source[i] === '\\') {
          i += 2;
          continue;
        }
        if (source[i] === '"') {
          i++;
          break;
        }
        i++;
      }
      blank(start, i);
      continue;
    }

    // Char literal (not a lifetime).
    if (char === "'") {
      if (next === '\\') {
        const start = i;
        i += 2;
        while (i < length) {
          if (source[i] === '\\') {
            i += 2;
            continue;
          }
          if (source[i] === "'") {
            i++;
            break;
          }
          i++;
        }
        blank(start, i);
        continue;
      }
      if (i + 2 < length && source[i + 2] === "'") {
        const start = i;
        i += 3;
        blank(start, i);
        continue;
      }
      // Lifetime or stray quote: skip only the quote.
      i++;
      continue;
    }

    i++;
  }

  return out.join('');
}

function collectRustFiles(target) {
  const stat = statSync(target);
  if (stat.isFile()) return [target];
  if (!stat.isDirectory()) return [];

  const files = [];
  for (const entry of readdirSync(target, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      if (SKIP_DIRS.has(entry.name)) continue;
      files.push(...collectRustFiles(path.join(target, entry.name)));
    } else if (entry.isFile() && entry.name.endsWith('.rs')) {
      files.push(path.join(target, entry.name));
    }
  }
  return files;
}

function displayPath(file) {
  const relative = path.relative(process.cwd(), file) || file;
  return relative.split(path.sep).join('/');
}

const targets = process.argv.slice(2).map((arg) => path.resolve(process.cwd(), arg));
if (targets.length === 0) {
  targets.push(path.join(REPO_ROOT, 'core'));
}

const files = new Set();
for (const target of targets) {
  if (!existsSync(target)) {
    console.error(`no-float check: path not found: ${target}`);
    process.exit(2);
  }
  for (const file of collectRustFiles(target)) files.add(file);
}
const sortedFiles = [...files].sort((a, b) => a.localeCompare(b));

if (sortedFiles.length === 0) {
  console.error('no-float check failed: no Rust files found to scan');
  process.exit(1);
}

let violations = 0;
for (const file of sortedFiles) {
  const source = readFileSync(file, 'utf8');
  const stripped = stripCommentsAndStrings(source);

  const lineStarts = [0];
  for (let i = 0; i < source.length; i++) {
    if (source[i] === '\n') lineStarts.push(i + 1);
  }
  const locate = (index) => {
    let lo = 0;
    let hi = lineStarts.length - 1;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (lineStarts[mid] <= index) lo = mid;
      else hi = mid - 1;
    }
    return { line: lo + 1, column: index - lineStarts[lo] + 1 };
  };

  const matches = [];
  for (const match of stripped.matchAll(FLOAT_TYPE_PATTERN)) {
    matches.push({ index: match.index, text: match[0], kind: 'type' });
  }
  for (const match of stripped.matchAll(FLOAT_LITERAL_PATTERN)) {
    matches.push({ index: match.index, text: match[0], kind: 'literal' });
  }
  matches.sort((a, b) => a.index - b.index);

  for (const match of matches) {
    const { line, column } = locate(match.index);
    const detail =
      match.kind === 'type'
        ? `forbidden float type \`${match.text}\``
        : `forbidden float literal \`${match.text}\``;
    console.error(
      `${displayPath(file)}:${line}:${column}: ${detail} (use integer math; PRD 4.1 / AC-2)`,
    );
    violations++;
  }
}

if (violations > 0) {
  console.error(
    `no-float check failed: ${violations} violation(s) in ${sortedFiles.length} Rust file(s) scanned`,
  );
  process.exit(1);
}

console.log(
  `no-float check passed: ${sortedFiles.length} Rust file(s) scanned, 0 float tokens`,
);
