/** Reads the bytes `begin` to `end` (exclusive) of the previewed file. */
export async function fetchRange(
  url: string,
  begin: number,
  end: number,
  signal: AbortSignal,
): Promise<Uint8Array<ArrayBuffer>> {
  const result = new Uint8Array(end - begin);
  let position = begin;
  // One response carries a limited number of bytes, so ask until all arrived.
  while (position < end) {
    const response = await fetch(url, { headers: { Range: `bytes=${position}-${end - 1}` }, signal });
    if (!response.ok) throw new Error(`the file could not be read (status ${response.status})`);
    const bytes = new Uint8Array(await response.arrayBuffer());
    // A server that ignores ranges sends the whole file.
    if (response.status === 200) return bytes.slice(begin, end);
    if (bytes.length === 0 || bytes.length > end - position) throw new Error("unexpected part of the file");
    result.set(bytes, position - begin);
    position += bytes.length;
  }
  return result;
}
