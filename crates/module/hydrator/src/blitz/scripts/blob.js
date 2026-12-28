(() => {
  const codec = globalThis.__cfCodec;
  const contents = new WeakMap();
  const blobBytes = (value) => contents.get(value) ?? null;
  const partBytes = (part) =>
    blobBytes(part) ??
    codec.binaryBody(part) ??
    new TextEncoder().encode(String(part));

  const concatenate = (chunks) => {
    const bytes = new Uint8Array(
      chunks.reduce((total, chunk) => total + chunk.length, 0),
    );
    let offset = 0;
    for (const chunk of chunks) {
      bytes.set(chunk, offset);
      offset += chunk.length;
    }
    return bytes;
  };

  const boundary = (index, size, fallback) => {
    if (index === undefined) return fallback;
    return index < 0 ? Math.max(size + index, 0) : Math.min(index, size);
  };

  class Blob {
    #type;

    constructor(parts = [], options = {}) {
      contents.set(this, concatenate(Array.from(parts, partBytes)));
      this.#type = String(options?.type ?? "").toLowerCase();
    }

    get size() {
      return contents.get(this).length;
    }
    get type() {
      return this.#type;
    }
    get [Symbol.toStringTag]() {
      return "Blob";
    }

    slice(start, end, type = "") {
      const bytes = contents.get(this);
      const from = boundary(start, bytes.length, 0);
      const to = boundary(end, bytes.length, bytes.length);
      return new Blob([bytes.slice(from, Math.max(from, to))], { type });
    }
    bytes() {
      return Promise.resolve(contents.get(this).slice());
    }
    arrayBuffer() {
      return this.bytes().then((bytes) => bytes.buffer);
    }
    text() {
      return this.bytes().then((bytes) => new TextDecoder().decode(bytes));
    }
  }

  codec.blobBytes = blobBytes;
  globalThis.Blob = Blob;
})();
