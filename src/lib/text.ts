/** Turning the bytes of a text file into something to show. */

/** Longer files are shown only up to here. */
export const TEXT_LIMIT = 2 * 1024 * 1024;

/**
 * Decodes UTF-8 or UTF-16 (with a byte order mark). Other bytes are read as the
 * Western Windows code page, so old files stay readable.
 */
export function decodeText(bytes: Uint8Array, truncated: boolean): string {
  if (bytes[0] === 0xff && bytes[1] === 0xfe) return new TextDecoder("utf-16le").decode(bytes);
  if (bytes[0] === 0xfe && bytes[1] === 0xff) return new TextDecoder("utf-16be").decode(bytes);
  try {
    // A cut-off file may end in the middle of a character; streaming holds
    // that part back instead of calling the whole file invalid.
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes, { stream: truncated });
  } catch {
    return new TextDecoder("windows-1252").decode(bytes);
  }
}

export function splitLines(text: string): string[] {
  const lines = text.split(/\r\n|\r|\n/);
  if (lines.length > 1 && lines[lines.length - 1] === "") lines.pop();
  return lines;
}

/**
 * Indents valid JSON, or returns `null` when it is not valid. Only white space
 * changes: rewriting parsed values would alter large numbers.
 */
export function formatJson(text: string): string | null {
  const source = text.replace(/^﻿/, "");
  try {
    JSON.parse(source);
  } catch {
    return null;
  }
  let out = "";
  let depth = 0;
  const newLine = () => `\n${"  ".repeat(depth)}`;
  const tokens = source.match(/"(?:[^"\\]|\\.)*"|[{}[\],:]|[^\s{}[\],:"]+/g) ?? [];
  for (let index = 0; index < tokens.length; index += 1) {
    const token = tokens[index]!;
    if (token === "{" || token === "[") {
      const close = token === "{" ? "}" : "]";
      if (tokens[index + 1] === close) {
        out += token + close;
        index += 1;
      } else {
        depth += 1;
        out += token + newLine();
      }
    } else if (token === "}" || token === "]") {
      depth -= 1;
      out += newLine() + token;
    } else if (token === ",") {
      out += token + newLine();
    } else if (token === ":") {
      out += ": ";
    } else {
      out += token;
    }
    // Deeply nested data would grow far beyond the original with indentation.
    if (out.length > TEXT_LIMIT * 4) return null;
  }
  return out;
}

export interface Table {
  rows: string[][];
  /** Rows or columns were left out. */
  partial: boolean;
}

/** The separator that occurs most in the first line, outside quotes. */
function delimiterOf(text: string): string {
  const counts: Record<string, number> = { ",": 0, ";": 0, "\t": 0 };
  let quoted = false;
  for (const character of text) {
    if (character === '"') quoted = !quoted;
    else if (!quoted && (character === "\n" || character === "\r")) break;
    else if (!quoted && character in counts) counts[character]! += 1;
  }
  return Object.entries(counts).sort((a, b) => b[1] - a[1])[0]![0];
}

export function parseCsv(text: string, maxRows = 501, maxColumns = 50): Table {
  const source = text.replace(/^﻿/, "");
  const delimiter = delimiterOf(source);
  const rows: string[][] = [];
  let row: string[] = [];
  let field = "";
  let quoted = false;
  let partial = false;

  const endField = () => {
    if (row.length < maxColumns) row.push(field);
    else partial = true;
    field = "";
  };
  const endRow = () => {
    endField();
    rows.push(row);
    row = [];
  };

  for (let index = 0; index < source.length; index += 1) {
    const character = source[index]!;
    if (quoted) {
      if (character !== '"') field += character;
      else if (source[index + 1] === '"') {
        field += '"';
        index += 1;
      } else quoted = false;
    } else if (character === '"' && field === "") quoted = true;
    else if (character === delimiter) endField();
    else if (character === "\n" || character === "\r") {
      if (character === "\r" && source[index + 1] === "\n") index += 1;
      endRow();
      if (rows.length >= maxRows) {
        return { rows, partial: partial || index + 1 < source.length };
      }
    } else field += character;
  }
  if (field !== "" || row.length > 0) endRow();
  return { rows, partial };
}
