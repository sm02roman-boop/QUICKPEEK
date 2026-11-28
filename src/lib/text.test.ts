import { describe, expect, test, vi } from "vitest";

import { fetchRange } from "./fetch";
import { formatDuration } from "./format";
import { decodeText, formatJson, parseCsv, splitLines } from "./text";

const bytes = (...values: number[]) => new Uint8Array(values);
const utf8 = (text: string) => new TextEncoder().encode(text);

describe("decodeText", () => {
  test("reads UTF-8 and UTF-16", () => {
    expect(decodeText(utf8("বাংলা 📷"), false)).toBe("বাংলা 📷");
    expect(decodeText(bytes(0xef, 0xbb, 0xbf, 0x61), false)).toBe("a");
    expect(decodeText(bytes(0xff, 0xfe, 0x61, 0), false)).toBe("a");
    expect(decodeText(bytes(0xfe, 0xff, 0, 0x61), false)).toBe("a");
  });

  test("keeps a cut-off UTF-8 file as UTF-8", () => {
    expect(decodeText(utf8("আম").slice(0, 4), true)).toBe("আ");
  });

  test("falls back to the Windows code page", () => {
    expect(decodeText(bytes(0x63, 0x61, 0x66, 0xe9), false)).toBe("café");
  });
});

test("splitLines handles every line ending", () => {
  expect(splitLines("a\r\nb\nc\rd\n")).toEqual(["a", "b", "c", "d"]);
  expect(splitLines("")).toEqual([""]);
});

describe("formatJson", () => {
  test("indents without changing values", () => {
    expect(formatJson('{"big":12345678901234567890,"s":"a{,}:\\"","e":[],"o":{}}')).toBe(
      '{\n  "big": 12345678901234567890,\n  "s": "a{,}:\\"",\n  "e": [],\n  "o": {}\n}',
    );
    expect(formatJson("[1,[true,null]]")).toBe("[\n  1,\n  [\n    true,\n    null\n  ]\n]");
  });

  test("rejects what is not JSON", () => {
    expect(formatJson("{a:1}")).toBeNull();
    expect(formatJson("// comment\n{}")).toBeNull();
  });

  test("gives up when indentation would explode", () => {
    const depth = 5000;
    expect(formatJson("[".repeat(depth) + "]".repeat(depth))).toBeNull();
  });
});

describe("parseCsv", () => {
  test("handles quotes, separators inside them and line breaks", () => {
    expect(parseCsv('a,b\r\n"1,2","say ""hi""\nagain"\r\n').rows).toEqual([
      ["a", "b"],
      ["1,2", 'say "hi"\nagain'],
    ]);
  });

  test("recognises semicolons and tabs", () => {
    expect(parseCsv("a;b;c\n1;2,5;3").rows[1]).toEqual(["1", "2,5", "3"]);
    expect(parseCsv("a\tb\n1\t2").rows[1]).toEqual(["1", "2"]);
  });

  test("limits rows and columns and says so", () => {
    expect(parseCsv("1\n2\n3\n", 2)).toEqual({ rows: [["1"], ["2"]], partial: true });
    expect(parseCsv("1\n2\n", 2)).toEqual({ rows: [["1"], ["2"]], partial: false });
    expect(parseCsv("a,b,c", 5, 2)).toEqual({ rows: [["a", "b"]], partial: true });
  });
});

test("formatDuration", () => {
  expect(formatDuration(5.4)).toBe("0:05");
  expect(formatDuration(65)).toBe("1:05");
  expect(formatDuration(3723)).toBe("1:02:03");
});

describe("fetchRange", () => {
  const file = utf8("0123456789");
  const signal = new AbortController().signal;

  test("asks again until the whole range has arrived", async () => {
    const asked: string[] = [];
    vi.stubGlobal("fetch", async (_: string, init: { headers: { Range: string } }) => {
      asked.push(init.headers.Range);
      const [, start, last] = /=(\d+)-(\d+)/.exec(init.headers.Range)!;
      // Like the app, send only a few bytes at a time and never past the end.
      const end = Math.min(Number(start) + 3, Number(last) + 1);
      return new Response(file.slice(Number(start), end), { status: 206 });
    });
    expect(await fetchRange("u", 2, 9, signal)).toEqual(file.slice(2, 9));
    expect(asked).toEqual(["bytes=2-8", "bytes=5-8", "bytes=8-8"]);
    vi.unstubAllGlobals();
  });

  test("cuts the part out of a whole file and reports failures", async () => {
    vi.stubGlobal("fetch", async () => new Response(file, { status: 200 }));
    expect(await fetchRange("u", 1, 3, signal)).toEqual(file.slice(1, 3));
    vi.stubGlobal("fetch", async () => new Response(null, { status: 404 }));
    await expect(fetchRange("u", 0, 1, signal)).rejects.toThrow("404");
    vi.stubGlobal("fetch", async () => new Response(new Uint8Array(), { status: 206 }));
    await expect(fetchRange("u", 0, 1, signal)).rejects.toThrow("unexpected");
    vi.unstubAllGlobals();
  });
});
